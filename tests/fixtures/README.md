# Authentication test fixtures

The Keycloak realm contains synthetic users for the disposable local integration runner. Its password and client configuration are for local tests only.

The two DER files are generated RSA private keys used exclusively by the Rust verifier tests. The matching public keys are in `oidc-test-jwks.json`. Never use these keys or the test realm in a deployed environment.
