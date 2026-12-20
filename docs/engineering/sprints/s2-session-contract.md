# Sprint 2 session contract

## Scope and dependencies

EPIC-101, TASK-103, TASK-104 and TASK-106 implement milestone M2 from [backlog §4](<../../../ChatGPT-Ide Project Rust Web3-20261205-0853.md>). The account endpoint and token validation from [Sprint 1](2026-12-sprint-01.md) remain unchanged. Tenant authorization is tracked under TASK-110 through TASK-112.

## Session flow

1. The web server creates a random state, nonce and PKCE verifier, stores the verifier and nonce in Redis for five minutes, and sets a short lived, HTTP only state cookie. The browser is redirected to the configured Keycloak authorization endpoint with the S256 challenge.
2. The callback checks the state cookie and consumes the Redis entry once. The web server sends the code, verifier and nonce to `POST /api/v1/auth/login`. The API exchanges the code with the configured public Keycloak client and fixed redirect URI. It verifies the ID token signature, issuer, audience and nonce, and verifies the access token for the API. The subjects must match.
3. The web server checks `GET /api/v1/auth/me` before creating a random session ID. Tokens stay in Redis. The browser receives only the HTTP only session cookie. Session lifetime is capped at eight hours and the provider refresh lifetime.
4. The web server refreshes through `POST /api/v1/auth/refresh` before access expiry. A Redis lock serializes refresh and logout for each session. A rotated refresh token replaces the old token. An invalid refresh ends the local session.
5. A same origin POST logs out. The web server deletes the local session and calls `POST /api/v1/auth/logout` to revoke the refresh token. It then redirects the browser to Keycloak's standard end session endpoint with the ID token hint and registered return URI. If revocation fails, the local session is still removed and the UI reports the incomplete provider logout.

The endpoint choices follow the [Keycloak OpenID Connect endpoint documentation](https://www.keycloak.org/securing-apps/oidc-layers). An issued access token can remain valid until expiry after logout. Configure short access token lifetimes and redact callback and logout query strings in infrastructure logs.

## API and failure behavior

All API responses use the existing standard envelope. Login accepts `code`, `code_verifier` and `nonce`. Refresh and logout accept `refresh_token`. Successful login and refresh return `access_token`, `refresh_token`, `id_token`, `expires_in` and `refresh_expires_in` in `data`. A refresh may omit the ID token, in which case the web server retains the original hint. Logout returns `data: {revoked: true}`.

Malformed requests return 400, rejected grants return 401, and unavailable provider or configuration returns 503. Error details never include credentials or provider responses. The web server uses a fixed callback and same origin logout checks. Production requires HTTPS and secure cookies. Local HTTP is explicitly enabled for the isolated development realm.

## Acceptance

- Real Keycloak login and refresh resolve the same active account through the existing API. Logout removes the local session and ends the provider session.
- Reused state, wrong nonce, invalid grants, expired sessions and cross origin logout are denied. Concurrent refreshes cannot overwrite a newer token.
- The interface handles loading, 401, 403 and 503, supports keyboard use and fits mobile screens. No token is exposed to browser JavaScript.
- Record Rust, web, browser and integration checks locally. Review session boundaries independently and record hosted and production evidence separately.
