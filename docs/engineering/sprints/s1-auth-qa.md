# S1-QA authentication verification

Run the authentication integration suite from the repository root with Docker Compose available.

```sh
python3 tests/auth_integration.py
```

The runner builds the API from the local checkout, applies the SQLx migration, and starts a disposable Compose project with PostgreSQL 16 and Keycloak 26.8.2. It uses synthetic accounts, real Keycloak-issued tokens, and dynamically assigned loopback ports. The runner removes its project containers, network, PostgreSQL volume, and API image during cleanup. It records status outcomes without printing bearer tokens. [Runner](../../../tests/auth_integration.py) · [Realm fixture](../../../tests/fixtures/keycloak-realm.json) · [Authentication contract](s1-auth-contract.md) · [Sprint 1](2026-12-sprint-01.md)

## Local results

The final run exited `0` against Keycloak 26.8.2 and PostgreSQL 16.16. All 20 HTTP checks and the API log redaction assertion passed. Docker resource checks confirmed removal of both disposable projects from the two QA runs.

| Case | Expected | Observed |
| --- | --- | --- |
| Active linked account with stored email or null | `200` with local UUID and stored email or null | Passed for both profile variants |
| Missing bearer or unsupported scheme | `401 AUTHENTICATION_REQUIRED` with bare Bearer challenge | Passed for both cases |
| Malformed bearer, invalid signature, wrong issuer, wrong audience, or ID token | `401 AUTHENTICATION_REQUIRED` with invalid-token challenge | Passed for all five cases |
| Short-lived token before and after expiry, plus fresh control | `200` before expiry, `401 AUTHENTICATION_REQUIRED` with invalid-token challenge after expiry, and `200` with a fresh token | Passed |
| Unlinked subject with matching email or inactive account | `403 ACCOUNT_ACCESS_DENIED` with identical public error content | Passed for both cases |
| PostgreSQL stopped and restarted | `503 AUTHENTICATION_UNAVAILABLE` followed by `200` | Passed |
| Cold verifier with Keycloak stopped and restarted | `503 AUTHENTICATION_UNAVAILABLE` followed by `200` | Passed |
| Unauthenticated health probes | `200` for liveness and readiness | Passed |
| API request log redaction | Captured logs exclude fixture credentials, JWTs, and account claims | Passed using in-memory checks against the actual fixture tokens, emails, subject IDs, and credentials |

The runner also checks correlation IDs, no-store caching, the standard response envelope, and empty public error details. For wrong issuer, the second local realm uses its own key, so the real integration result verifies rejection of the foreign-realm token. The isolated not-before and signing-key rotation checks are tracked with the Rust verifier tests. Hosted CI is tracked under S1-CI.
