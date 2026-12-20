#!/bin/sh
set -eu
psql --username "$POSTGRES_USER" --dbname postgres --set ON_ERROR_STOP=1 <<'SQL'
\getenv app_password MEDPROOF_DB_PASSWORD
\getenv kc_password KC_DB_PASSWORD
CREATE ROLE medproof_app LOGIN PASSWORD :'app_password';
CREATE ROLE keycloak LOGIN PASSWORD :'kc_password';
CREATE DATABASE medproof OWNER medproof_app;
CREATE DATABASE keycloak OWNER keycloak;
REVOKE CONNECT ON DATABASE medproof FROM PUBLIC;
REVOKE CONNECT ON DATABASE keycloak FROM PUBLIC;
SQL
