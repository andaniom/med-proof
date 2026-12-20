# MedProof

MedProof is a digital trust platform for healthcare documents. The current development slice runs the Axum API, PostgreSQL, and MinIO locally.

## Run locally

Docker with Compose v2 or newer is required. Create a local environment file with unique development passwords.

```sh
(umask 077; set -C; {
  printf 'MEDPROOF_POSTGRES_PASSWORD=%s\n' "$(openssl rand -hex 24)"
  printf 'MEDPROOF_MINIO_ROOT_PASSWORD=%s\n' "$(openssl rand -hex 24)"
} > .env)
docker compose up --build --wait
```

The MinIO image compiles the upstream security release on the first build. This can take several minutes and requires internet access. API and S3 ports default to 8080 and 9000 on loopback. Set `MEDPROOF_API_PORT` and `MEDPROOF_S3_PORT` in `.env` to change them. Generate the passwords before the first startup because PostgreSQL initializes its stored credentials when it creates the data volume.

```sh
curl --fail-with-body http://127.0.0.1:8080/api/v1/health/live
curl --fail-with-body http://127.0.0.1:8080/api/v1/health/ready
curl --fail http://127.0.0.1:9000/minio/health/ready
```

Liveness reports that HTTP requests are being served. Readiness checks PostgreSQL within two seconds and returns HTTP 503 when it is unavailable. MinIO has its own readiness endpoint. The API serves public health probes with the standard MedProof response envelope. See the [OpenAPI contract](docs/api/openapi.yaml).

Use synthetic data with this local stack. PostgreSQL is private to the Compose network. The API and MinIO use local HTTP. `docker compose down` stops the stack and preserves both data volumes.

## Run database migrations

On the local Compose stack, start PostgreSQL, build the API image, and run the explicit migration command.

```sh
docker compose up -d --wait database
docker compose build api
docker compose run --rm --no-deps api migrate
```

The runner uses SQLx migration history and checksums. Run it again to apply new versions, and preserve files that have already been applied. For shared environments, invoke `medproof-api migrate` with `DATABASE_URL` pointing to the target database and using its migration role. API server startup and health checks keep their existing behavior.

To verify the identity and tenancy schema on a disposable local database, run the assertions after migrating. The assertions roll back their fixtures and test table.

```sh
docker compose exec -T database psql -X -v ON_ERROR_STOP=1 -U medproof -d medproof < tests/identity_schema.sql
```

## Verify Rust changes

Use Rust 1.96 with the `rustfmt` and `clippy` components, or run the commands inside the same `rust:1.96-bookworm` image used for the build.

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
```

See the [foundation assessment and plan](docs/FOUNDATION.md) for scope, decisions, and acceptance criteria.

## Configure Keycloak authentication

Set `MEDPROOF_OIDC_ISSUER` to the exact Keycloak realm issuer and `MEDPROOF_OIDC_AUDIENCE` to the MedProof API audience added by the realm's access-token audience mapper. Use HTTPS for normal deployments. `MEDPROOF_OIDC_ALLOW_HTTP=true` permits the isolated local fixture to use HTTP.

`GET /api/v1/auth/me` reads the active local account identified by the access token's issuer and subject. Provision the account before exercising this endpoint. See the [authentication contract](docs/engineering/sprints/s1-auth-contract.md) for expected failures and responses.

## Run the sign-in flow locally

The Sprint 2 setup starts an isolated PostgreSQL, Redis and Keycloak environment. It generates local credentials in the ignored `.env.sprint2` file and seeds a synthetic account.

```sh
bash scripts/sprint2-local.sh up
npm ci --prefix apps/web
bash scripts/sprint2-local.sh run
```

Open [http://localhost:3000](http://localhost:3000). The local Keycloak username is `local-issuer`. Its generated password is stored in `.env.sprint2` as `MEDPROOF_LOCAL_PASSWORD`. The API listens on port 18080. Stop the processes with Ctrl+C. Run `bash scripts/sprint2-local.sh down` to stop the containers while preserving the database volume.

To verify the browser flow while the services are running, install Chromium with `npx --prefix apps/web playwright install chromium` and run `bash scripts/sprint2-local.sh verify`.

The web server stores tokens in Redis and sends an HTTP only session cookie to the browser. Configure the exact issuer, audience, client ID and callback URI on the API. Configure the web origin, API URL and Redis URL on the web server. Use HTTPS for the issuer, web origin and API, and TLS for Redis in shared environments. The HTTP overrides are restricted to loopback in the web application and are intended only for local development.

Register the exact callback and post logout redirect URI with the Keycloak client. Configure its access token audience mapper and require S256 PKCE. Redact authorization codes and ID token hints from proxy and identity provider access logs. Revoking a refresh token and ending the browser session do not immediately invalidate an already issued JWT at the API. Its validity is bounded by its expiry.

See the [session contract](docs/engineering/sprints/s2-session-contract.md) and [Sprint 2 record](docs/engineering/sprints/2026-12-sprint-02.md).

## Engineering workflow

See the [MedProof SDLC](docs/engineering/SDLC.md) for orchestration roles, file ownership, handoffs, and verification gates.
