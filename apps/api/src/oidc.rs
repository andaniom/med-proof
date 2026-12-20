use std::{
    collections::{HashMap, hash_map::Entry},
    env, io,
    time::{Duration, Instant},
};

use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode, decode_header};
use reqwest::{Client, Url, redirect::Policy};
use serde::Deserialize;
use tokio::sync::Mutex;

const HTTP_TIMEOUT: Duration = Duration::from_secs(3);
const JWKS_TTL: Duration = Duration::from_secs(300);
const REFRESH_INTERVAL: Duration = Duration::from_secs(3);
const MAX_JWKS_BYTES: usize = 256 * 1024;
const MAX_TOKEN_BYTES: usize = 16 * 1024;

pub struct Verifier {
    client: Client,
    jwks_url: Url,
    validation: Validation,
    cache: Mutex<KeyCache>,
    refresh: Mutex<()>,
}

#[derive(Default)]
struct KeyCache {
    keys: HashMap<String, DecodingKey>,
    fetched_at: Option<Instant>,
    last_attempt: Option<Instant>,
    refresh_failed: bool,
}

impl KeyCache {
    fn fresh_key(&self, kid: &str) -> Option<DecodingKey> {
        if self
            .fetched_at
            .is_some_and(|time| time.elapsed() < JWKS_TTL)
        {
            return self.keys.get(kid).cloned();
        }
        None
    }
}

#[derive(Clone, Copy)]
pub enum VerifyError {
    Invalid,
    Unavailable,
}

#[derive(Deserialize)]
pub struct Identity {
    pub iss: String,
    pub sub: String,
    #[serde(rename = "typ")]
    token_type: String,
    #[serde(default, rename = "nbf")]
    _not_before: Option<u64>,
}

#[derive(Deserialize)]
struct Jwks {
    keys: Vec<Jwk>,
}

#[derive(Deserialize)]
struct Jwk {
    kid: Option<String>,
    kty: String,
    alg: Option<String>,
    #[serde(rename = "use")]
    usage: Option<String>,
    n: Option<String>,
    e: Option<String>,
}

impl Verifier {
    pub fn from_env() -> io::Result<Option<Self>> {
        let issuer = read_setting("MEDPROOF_OIDC_ISSUER")?;
        let audience = read_setting("MEDPROOF_OIDC_AUDIENCE")?;
        match (issuer, audience) {
            (None, None) => Ok(None),
            (Some(issuer), Some(audience)) => {
                let allow_http = match read_setting("MEDPROOF_OIDC_ALLOW_HTTP")?.as_deref() {
                    None | Some("false") => false,
                    Some("true") => true,
                    _ => {
                        return Err(invalid_config(
                            "MEDPROOF_OIDC_ALLOW_HTTP must be true or false",
                        ));
                    }
                };
                Self::new(&issuer, &audience, allow_http).map(Some)
            }
            _ => Err(invalid_config(
                "Set both MEDPROOF_OIDC_ISSUER and MEDPROOF_OIDC_AUDIENCE",
            )),
        }
    }

    fn new(issuer: &str, audience: &str, allow_http: bool) -> io::Result<Self> {
        let issuer_url =
            Url::parse(issuer).map_err(|_| invalid_config("Invalid MEDPROOF_OIDC_ISSUER"))?;
        if !(issuer_url.scheme() == "https" || (allow_http && issuer_url.scheme() == "http"))
            || issuer_url.host_str().is_none()
            || !issuer_url.username().is_empty()
            || issuer_url.password().is_some()
            || issuer_url.query().is_some()
            || issuer_url.fragment().is_some()
            || issuer.trim() != issuer
            || audience.trim().is_empty()
        {
            return Err(invalid_config("Invalid OIDC issuer URL or audience"));
        }
        let jwks_url = Url::parse(&format!(
            "{}/protocol/openid-connect/certs",
            issuer.trim_end_matches('/')
        ))
        .map_err(|_| invalid_config("Invalid OIDC JWKS URL"))?;
        let client = Client::builder()
            .timeout(HTTP_TIMEOUT)
            .redirect(Policy::none())
            .no_proxy()
            .build()
            .map_err(|_| io::Error::other("Could not initialize OIDC HTTP client"))?;

        let mut validation = Validation::new(Algorithm::RS256);
        validation.leeway = 5;
        validation.validate_nbf = true;
        validation.set_required_spec_claims(&["exp", "iss", "aud", "sub"]);
        validation.set_audience(&[audience]);
        validation.set_issuer(&[issuer]);

        Ok(Self {
            client,
            jwks_url,
            validation,
            cache: Mutex::new(KeyCache::default()),
            refresh: Mutex::new(()),
        })
    }

    pub async fn verify(&self, token: &str) -> Result<Identity, VerifyError> {
        let key = self.token_key(token).await?;
        let claims = decode::<Identity>(token, &key, &self.validation)
            .map_err(|_| VerifyError::Invalid)?
            .claims;
        if claims.token_type != "Bearer" || claims.sub.trim().is_empty() {
            return Err(VerifyError::Invalid);
        }
        Ok(claims)
    }

    pub async fn verify_id(
        &self,
        token: &str,
        client_id: &str,
        nonce: &str,
    ) -> Result<Identity, VerifyError> {
        #[derive(Deserialize)]
        struct IdClaims {
            #[serde(flatten)]
            identity: Identity,
            aud: serde_json::Value,
            nonce: String,
            azp: Option<String>,
        }

        let key = self.token_key(token).await?;
        let mut validation = self.validation.clone();
        validation.set_audience(&[client_id]);
        let claims = decode::<IdClaims>(token, &key, &validation)
            .map_err(|_| VerifyError::Invalid)?
            .claims;
        if claims.identity.token_type != "ID"
            || claims.identity.sub.trim().is_empty()
            || claims.nonce != nonce
            || (claims.aud.as_array().is_some_and(|aud| aud.len() > 1) && claims.azp.is_none())
            || claims.azp.as_deref().is_some_and(|azp| azp != client_id)
        {
            return Err(VerifyError::Invalid);
        }
        Ok(claims.identity)
    }

    async fn token_key(&self, token: &str) -> Result<DecodingKey, VerifyError> {
        if token.len() > MAX_TOKEN_BYTES {
            return Err(VerifyError::Invalid);
        }
        let header = decode_header(token).map_err(|_| VerifyError::Invalid)?;
        if header.alg != Algorithm::RS256 {
            return Err(VerifyError::Invalid);
        }
        let kid = header
            .kid
            .filter(|id| !id.trim().is_empty())
            .ok_or(VerifyError::Invalid)?;
        self.key(&kid).await
    }

    async fn key(&self, kid: &str) -> Result<DecodingKey, VerifyError> {
        if let Some(key) = self.cache.lock().await.fresh_key(kid) {
            return Ok(key);
        }

        let _refresh = self.refresh.lock().await;
        {
            let mut cache = self.cache.lock().await;
            if let Some(key) = cache.fresh_key(kid) {
                return Ok(key);
            }
            if cache
                .last_attempt
                .is_some_and(|time| time.elapsed() < REFRESH_INTERVAL)
            {
                return Err(if cache.refresh_failed {
                    VerifyError::Unavailable
                } else {
                    VerifyError::Invalid
                });
            }
            // Treat a cancelled or failed fetch as an unavailable refresh.
            cache.refresh_failed = true;
            cache.last_attempt = Some(Instant::now());
        }

        let keys = self.fetch_keys().await?;
        let mut cache = self.cache.lock().await;
        cache.keys = keys;
        cache.fetched_at = Some(Instant::now());
        cache.refresh_failed = false;
        cache.fresh_key(kid).ok_or(VerifyError::Invalid)
    }

    async fn fetch_keys(&self) -> Result<HashMap<String, DecodingKey>, VerifyError> {
        let mut response = self
            .client
            .get(self.jwks_url.clone())
            .send()
            .await
            .map_err(|_| VerifyError::Unavailable)?;
        if !response.status().is_success() {
            return Err(VerifyError::Unavailable);
        }

        let mut body = Vec::new();
        while let Some(chunk) = response
            .chunk()
            .await
            .map_err(|_| VerifyError::Unavailable)?
        {
            if chunk.len() > MAX_JWKS_BYTES - body.len() {
                return Err(VerifyError::Unavailable);
            }
            body.extend_from_slice(&chunk);
        }

        let jwks: Jwks = serde_json::from_slice(&body).map_err(|_| VerifyError::Unavailable)?;
        let mut keys = HashMap::new();
        for key in jwks.keys {
            if key.kty != "RSA"
                || key
                    .alg
                    .as_deref()
                    .is_some_and(|algorithm| algorithm != "RS256")
                || key.usage.as_deref().is_some_and(|usage| usage != "sig")
            {
                continue;
            }
            let (Some(kid), Some(modulus), Some(exponent)) = (key.kid, key.n, key.e) else {
                continue;
            };
            if kid.trim().is_empty() {
                continue;
            }
            let decoding_key = DecodingKey::from_rsa_components(&modulus, &exponent)
                .map_err(|_| VerifyError::Unavailable)?;
            match keys.entry(kid) {
                Entry::Vacant(entry) => {
                    entry.insert(decoding_key);
                }
                Entry::Occupied(_) => return Err(VerifyError::Unavailable),
            }
        }
        if keys.is_empty() {
            return Err(VerifyError::Unavailable);
        }
        Ok(keys)
    }
}

fn invalid_config(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}

pub(crate) fn read_setting(name: &'static str) -> io::Result<Option<String>> {
    match env::var(name) {
        Ok(value) if value.is_empty() => Ok(None),
        Ok(value) => Ok(Some(value)),
        Err(env::VarError::NotPresent) => Ok(None),
        Err(env::VarError::NotUnicode(_)) => Err(invalid_config(name)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{Json, Router, routing::get};
    use jsonwebtoken::{EncodingKey, Header, encode};
    use serde_json::{Value, json};
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };
    use tokio::{net::TcpListener, sync::RwLock};

    // Synthetic keys used only by the verifier tests.
    const TEST_KEY_1: &[u8] = include_bytes!("../../../tests/fixtures/oidc-test-key-1.der");
    const TEST_KEY_2: &[u8] = include_bytes!("../../../tests/fixtures/oidc-test-key-2.der");
    const TEST_JWKS: &str = include_str!("../../../tests/fixtures/oidc-test-jwks.json");

    fn token(issuer: &str, key_id: &str, key: &[u8], nbf: u64) -> String {
        let now = chrono::Utc::now().timestamp() as u64;
        let mut header = Header::new(Algorithm::RS256);
        header.kid = Some(key_id.to_owned());
        encode(
            &header,
            &json!({"iss": issuer, "sub": "synthetic-subject", "aud": "medproof", "exp": now + 300, "nbf": nbf, "typ": "Bearer"}),
            &EncodingKey::from_rsa_der(key),
        ).unwrap()
    }

    #[tokio::test]
    async fn id_token_requires_matching_nonce_and_authorized_party() {
        let issuer = "https://id.example/realms/test";
        let verifier = Verifier::new(issuer, "medproof", false).unwrap();
        let keys: Vec<Value> = serde_json::from_str(TEST_JWKS).unwrap();
        {
            let mut cache = verifier.cache.lock().await;
            cache.keys.insert(
                "key-1".into(),
                DecodingKey::from_rsa_components(
                    keys[0]["n"].as_str().unwrap(),
                    keys[0]["e"].as_str().unwrap(),
                )
                .unwrap(),
            );
            cache.fetched_at = Some(Instant::now());
        }
        let mut header = Header::new(Algorithm::RS256);
        header.kid = Some("key-1".into());
        let mut claims = json!({
            "iss": issuer, "sub": "synthetic", "aud": ["web", "other"],
            "exp": chrono::Utc::now().timestamp() + 300, "typ": "ID", "nonce": "expected"
        });
        let sign = |claims: &Value| {
            encode(&header, claims, &EncodingKey::from_rsa_der(TEST_KEY_1)).unwrap()
        };
        assert!(matches!(
            verifier.verify_id(&sign(&claims), "web", "expected").await,
            Err(VerifyError::Invalid)
        ));
        claims["azp"] = json!("other");
        assert!(matches!(
            verifier.verify_id(&sign(&claims), "web", "expected").await,
            Err(VerifyError::Invalid)
        ));
        claims["azp"] = json!("web");
        assert!(
            verifier
                .verify_id(&sign(&claims), "web", "expected")
                .await
                .is_ok()
        );
        assert!(matches!(
            verifier.verify_id(&sign(&claims), "web", "wrong").await,
            Err(VerifyError::Invalid)
        ));
    }

    #[tokio::test]
    async fn validates_not_before_and_refreshes_rotated_keys() {
        let keys: Vec<Value> = serde_json::from_str(TEST_JWKS).unwrap();
        let published = Arc::new(RwLock::new(json!({"keys": [keys[0]]})));
        let requests = Arc::new(AtomicUsize::new(0));
        let app = Router::new().route(
            "/realms/test/protocol/openid-connect/certs",
            get({
                let published = Arc::clone(&published);
                let requests = Arc::clone(&requests);
                move || async move {
                    requests.fetch_add(1, Ordering::SeqCst);
                    Json(published.read().await.clone())
                }
            }),
        );
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let issuer = format!("http://{}/realms/test", listener.local_addr().unwrap());
        let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        let verifier = Verifier::new(&issuer, "medproof", true).unwrap();
        let now = chrono::Utc::now().timestamp() as u64;
        let first = token(&issuer, "key-1", TEST_KEY_1, now);
        assert!(verifier.verify(&first).await.is_ok());
        let future = token(&issuer, "key-1", TEST_KEY_1, now + 120);
        assert!(matches!(
            verifier.verify(&future).await,
            Err(VerifyError::Invalid)
        ));
        assert_eq!(requests.load(Ordering::SeqCst), 1);

        *published.write().await = json!({"keys": [keys[1]]});
        let rotated = token(&issuer, "key-2", TEST_KEY_2, now);
        assert!(matches!(
            verifier.verify(&rotated).await,
            Err(VerifyError::Invalid)
        ));
        assert_eq!(requests.load(Ordering::SeqCst), 1);
        // Advance the refresh cooldown without sleeping in the test.
        verifier.cache.lock().await.last_attempt = None;
        assert!(verifier.verify(&rotated).await.is_ok());
        assert_eq!(requests.load(Ordering::SeqCst), 2);
        assert!(matches!(
            verifier.verify(&first).await,
            Err(VerifyError::Invalid)
        ));
        assert_eq!(requests.load(Ordering::SeqCst), 2);
        server.abort();
    }

    #[tokio::test]
    async fn fresh_key_lookup_does_not_wait_for_in_flight_refresh() {
        let verifier = Verifier::new("https://id.example/realms/test", "medproof", false).unwrap();
        {
            let mut cache = verifier.cache.lock().await;
            cache.keys.insert(
                "known".to_owned(),
                DecodingKey::from_rsa_components("Aw", "Aw").unwrap(),
            );
            cache.fetched_at = Some(Instant::now());
        }
        let _refresh_in_progress = verifier.refresh.lock().await;
        let result = tokio::time::timeout(Duration::from_millis(100), verifier.key("known")).await;
        assert!(matches!(result, Ok(Ok(_))));
    }
}
