# Sprint 1 authentication contract

S1-ARCH defines the contract for TASK-102 and TASK-105. The endpoint identifies a pre-provisioned MedProof account. Tenant membership, login, refresh, and logout are separate backlog items. The standard envelope and correlation headers apply, and both existing health probes remain public. [API Contract §§3.1–3.2 and backlog §4](<../../../ChatGPT-Ide Project Rust Web3-20261205-0853.md>) · [Sprint 1](2026-12-sprint-01.md)

## Trust and account resolution

- Configure one exact Keycloak realm issuer and a dedicated MedProof API audience. Configure the realm to add that audience to access tokens through an access-token audience mapper. Use HTTPS outside isolated local fixtures. Retrieve public signing keys only from the configured realm's trusted JWKS endpoint, with bounded timeouts and redirects disabled. Token-supplied key URLs and keys play no part in trust decisions. [Keycloak OIDC endpoints](https://www.keycloak.org/securing-apps/oidc-layers) · [Keycloak audience mapper](https://www.keycloak.org/docs/latest/server_admin/index.html#_audience)
- Accept one `Authorization: Bearer <access_token>` credential. Require an RS256 signature verified with the matching trusted `kid`, a Keycloak bearer access token with payload `typ=Bearer` for the sprint realm profile, exact `iss`, the API audience in `aud`, a nonblank `sub`, and a valid `exp`. Honor `nbf` when present. Use a small, documented clock-skew allowance consistently. An authorized party claim such as `azp` does not replace `aud`. [JWT Best Current Practices §§3.1 and 3.8–3.12](https://www.rfc-editor.org/rfc/rfc8725.html#section-3)
- Bound JWKS cache lifetime. Refresh once for a previously unseen `kid`, coalescing or throttling misses so arbitrary key IDs cannot drive unlimited upstream requests. Reject an absent key after successful lookup. If verification depends on unavailable keys, return 503. A still-valid cached key can continue to verify requests during a temporary provider outage.
- After verifying the token, query `users` with bound parameters using the exact `oidc_issuer = iss` and `oidc_subject = sub` pair. Only `status = 'ACTIVE'` grants access. The endpoint reads the stored local UUID and optional email. Account provisioning and linking remain explicit operations, and token email, claimed roles, and request tenant IDs do not affect identity resolution. [Identity migration](../../../migrations/202612050001_identity_and_tenancy.sql)

## HTTP contract

`GET /api/v1/auth/me` takes no body or tenant parameter. Responses use `Cache-Control: no-store` and the existing `X-Request-ID` header. Success `data` contains `id` as a UUID string and `email` as a string or `null`. On failure, return the standard error envelope with the stable code below and a generic message. Keep `details` empty. Put the bearer scheme, nullable email, statuses, and challenge header in OpenAPI. [Existing OpenAPI contract](../../api/openapi.yaml) · [RFC 6750 §§2.1 and 3](https://www.rfc-editor.org/rfc/rfc6750.html#section-3)

| Status | Condition | Response |
| --- | --- | --- |
| `200` | Valid token and an active local account | `data: {id, email}` |
| `401` | Missing authorization header or unsupported authentication scheme | `AUTHENTICATION_REQUIRED`, `WWW-Authenticate: Bearer` |
| `401` | Invalid presented bearer token or ambiguous bearer credentials | `AUTHENTICATION_REQUIRED`, `WWW-Authenticate: Bearer error="invalid_token"` |
| `403` | Valid token with no matching account or a nonactive account | `ACCOUNT_ACCESS_DENIED`, with the same public response in both cases |
| `503` | Required authentication configuration, signing keys, or the account database are unavailable | `AUTHENTICATION_UNAVAILABLE`, with no upstream details |

Log request ID, route, status, and bounded diagnostic categories. Keep headers, JWTs, claims, emails, credentials, and detailed upstream errors out of request logs and API errors.

## Local verification matrix

Use synthetic users with a real local Keycloak realm and migrated PostgreSQL. Issue real access and ID tokens from the fixture realm and test the following against the running API. Record the status, stable error code, challenge header, and envelope without saving token values.

| Case | Expected |
| --- | --- |
| Matching issuer, audience and active account, with and without stored email | `200`, local UUID and stored email or `null` |
| No bearer credentials | `401`, bare Bearer challenge |
| Expired, not yet valid, wrong issuer or audience, malformed, invalid signature, or wrong token type | `401`, `invalid_token` challenge |
| Valid token for unknown or nonactive account | `403` in both cases |
| Verifier has no usable signing keys, or PostgreSQL is unavailable after verification | `503`, no provider or database details |
| Signing key rotates | A new valid token succeeds after resolving its `kid`, with bounded refresh under repeated misses |
| Public health probes without credentials | Normal liveness and database-readiness responses |
