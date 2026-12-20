# MedProof deployment

This configuration runs an isolated PostgreSQL database, Redis-backed web sessions, Keycloak, the API and the web application. Only the three application listeners are published on loopback. The Redis and web containers share a network namespace so Redis can listen on loopback only.

## Release

Build the API from `apps/api/Dockerfile` and the web from `infrastructure/deploy/web.Dockerfile` for the server architecture. Tag both images with the release commit and update the image tags in the deployment Compose file. The deployed release used a resource-limited native build on the server with the same source and build steps.

Create a root-readable `.env` beside `compose.yml` with unique random hexadecimal values for `POSTGRES_ADMIN_PASSWORD`, `MEDPROOF_DB_PASSWORD`, `KC_DB_PASSWORD`, `REDIS_PASSWORD`, `KC_ADMIN_PASSWORD` and an admin name in `KC_ADMIN_USER`. Never commit this file. The database initialization script runs only on a new PostgreSQL volume. Back up the database before changing releases or running migrations.

Run Compose with the deployment directory as the working directory.

1. Start `database` and `redis` and check their health.
2. Run `docker compose run --rm api migrate`.
3. Start `keycloak`, `api` and `web`.
4. Install `nginx.conf` as the dedicated site configuration and run `nginx -t` before reloading. The certificate paths reference the existing wildcard certificate managed by the server panel. Verify its renewal and hostname coverage when rotating it.
5. Verify the public web page, API readiness, OIDC discovery and sign-in redirect. Check the full sign-in with an authorized provisioned account.

The realm imports on first startup. Existing realms are not overwritten by imports. Provision an enabled Keycloak user and an active MedProof `users` row with the exact issuer and subject. Tenant access additionally requires an active membership. No default users are created. Keycloak administration is blocked at the public proxy and must be performed through the server's private administrative access.

The proxy disables request and error logging for this site to avoid recording OAuth callback parameters. Monitor container health and availability independently. Roll back by restoring the previous image tags and configuration after checking migration compatibility. Never remove the database volume as part of a rollback.
