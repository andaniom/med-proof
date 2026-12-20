use std::{io, time::Duration};

use reqwest::{Client, StatusCode, Url, redirect::Policy};
use serde::{Deserialize, Serialize};

use crate::oidc::{Verifier, VerifyError, read_setting};

const MAX_RESPONSE: usize = 64 * 1024;

pub struct SessionProvider {
    client: Client,
    token_url: Url,
    revoke_url: Url,
    client_id: String,
    redirect_uri: String,
}

#[derive(Clone, Copy)]
pub enum SessionError {
    Invalid,
    Unavailable,
}

#[derive(Deserialize, Serialize)]
pub struct Tokens {
    pub access_token: String,
    pub refresh_token: String,
    pub id_token: Option<String>,
    pub expires_in: u64,
    pub refresh_expires_in: u64,
}

#[derive(Deserialize)]
struct ProviderError {
    error: String,
}

impl SessionProvider {
    pub fn from_env() -> io::Result<Option<Self>> {
        let client_id = read_setting("MEDPROOF_OIDC_CLIENT_ID")?;
        let redirect_uri = read_setting("MEDPROOF_OIDC_REDIRECT_URI")?;
        match (client_id, redirect_uri) {
            (None, None) => Ok(None),
            (Some(client_id), Some(redirect_uri)) => {
                let issuer = read_setting("MEDPROOF_OIDC_ISSUER")?
                    .ok_or_else(|| invalid_config("OIDC issuer is required for sessions"))?;
                let allow_http =
                    read_setting("MEDPROOF_OIDC_ALLOW_HTTP")?.as_deref() == Some("true");
                let redirect = Url::parse(&redirect_uri)
                    .map_err(|_| invalid_config("Invalid OIDC redirect URI"))?;
                if client_id.trim() != client_id
                    || client_id.is_empty()
                    || !(redirect.scheme() == "https"
                        || (allow_http && redirect.scheme() == "http"))
                    || redirect.host_str().is_none()
                    || !redirect.username().is_empty()
                    || redirect.password().is_some()
                    || redirect.query().is_some()
                    || redirect.fragment().is_some()
                {
                    return Err(invalid_config("Invalid OIDC session configuration"));
                }
                let endpoint = |name: &str| {
                    Url::parse(&format!(
                        "{}/protocol/openid-connect/{name}",
                        issuer.trim_end_matches('/')
                    ))
                    .map_err(|_| invalid_config("Invalid OIDC endpoint"))
                };
                let client = Client::builder()
                    .timeout(Duration::from_secs(5))
                    .redirect(Policy::none())
                    .no_proxy()
                    .build()
                    .map_err(|_| io::Error::other("Could not initialize session client"))?;
                Ok(Some(Self {
                    client,
                    token_url: endpoint("token")?,
                    revoke_url: endpoint("revoke")?,
                    client_id,
                    redirect_uri,
                }))
            }
            _ => Err(invalid_config("Set both OIDC client ID and redirect URI")),
        }
    }

    pub async fn login(
        &self,
        verifier: &Verifier,
        code: &str,
        code_verifier: &str,
        nonce: &str,
    ) -> Result<Tokens, SessionError> {
        let tokens = self
            .exchange(&[
                ("grant_type", "authorization_code"),
                ("client_id", &self.client_id),
                ("redirect_uri", &self.redirect_uri),
                ("code", code),
                ("code_verifier", code_verifier),
            ])
            .await?;
        let id_token = tokens.id_token.as_deref().ok_or(SessionError::Invalid)?;
        let id = verifier
            .verify_id(id_token, &self.client_id, nonce)
            .await
            .map_err(map_verify)?;
        let access = verifier
            .verify(&tokens.access_token)
            .await
            .map_err(map_verify)?;
        if id.iss != access.iss || id.sub != access.sub {
            return Err(SessionError::Invalid);
        }
        Ok(tokens)
    }

    pub async fn refresh(
        &self,
        verifier: &Verifier,
        refresh_token: &str,
    ) -> Result<Tokens, SessionError> {
        let tokens = self
            .exchange(&[
                ("grant_type", "refresh_token"),
                ("client_id", &self.client_id),
                ("refresh_token", refresh_token),
            ])
            .await?;
        verifier
            .verify(&tokens.access_token)
            .await
            .map_err(map_verify)?;
        // The original, verified ID token remains the logout hint.
        Ok(Tokens {
            id_token: None,
            ..tokens
        })
    }

    pub async fn revoke(&self, refresh_token: &str) -> Result<(), SessionError> {
        let response = self
            .client
            .post(self.revoke_url.clone())
            .form(&[
                ("client_id", self.client_id.as_str()),
                ("token", refresh_token),
                ("token_type_hint", "refresh_token"),
            ])
            .send()
            .await
            .map_err(|_| SessionError::Unavailable)?;
        if response.status().is_success() {
            Ok(())
        } else {
            Err(SessionError::Unavailable)
        }
    }

    async fn exchange(&self, form: &[(&str, &str)]) -> Result<Tokens, SessionError> {
        let mut response = self
            .client
            .post(self.token_url.clone())
            .form(form)
            .send()
            .await
            .map_err(|_| SessionError::Unavailable)?;
        let status = response.status();
        let mut body = Vec::new();
        while let Some(chunk) = response
            .chunk()
            .await
            .map_err(|_| SessionError::Unavailable)?
        {
            if chunk.len() > MAX_RESPONSE - body.len() {
                return Err(SessionError::Unavailable);
            }
            body.extend_from_slice(&chunk);
        }
        if status == StatusCode::BAD_REQUEST
            && serde_json::from_slice::<ProviderError>(&body)
                .is_ok_and(|e| e.error == "invalid_grant")
        {
            return Err(SessionError::Invalid);
        }
        if !status.is_success() {
            return Err(SessionError::Unavailable);
        }
        let tokens: Tokens =
            serde_json::from_slice(&body).map_err(|_| SessionError::Unavailable)?;
        if tokens.access_token.is_empty()
            || tokens.refresh_token.is_empty()
            || tokens.expires_in == 0
            || tokens.refresh_expires_in == 0
        {
            return Err(SessionError::Unavailable);
        }
        Ok(tokens)
    }
}

fn map_verify(error: VerifyError) -> SessionError {
    match error {
        VerifyError::Invalid => SessionError::Invalid,
        VerifyError::Unavailable => SessionError::Unavailable,
    }
}

fn invalid_config(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}
