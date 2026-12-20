#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

if [[ ! -e .env.sprint2 ]]; then
  umask 077
  python3 - <<'PY'
import secrets, shlex
from pathlib import Path
password = secrets.token_hex(24)
values = {
    "MEDPROOF_POSTGRES_PASSWORD": password,
    "MEDPROOF_LOCAL_PASSWORD": secrets.token_urlsafe(24),
    "DATABASE_URL": f"postgresql://medproof:{password}@127.0.0.1:55432/medproof?sslmode=disable",
    "MEDPROOF_BIND_ADDRESS": "127.0.0.1:18080",
    "MEDPROOF_API_URL": "http://127.0.0.1:18080",
    "MEDPROOF_WEB_ORIGIN": "http://localhost:3000",
    "MEDPROOF_WEB_ALLOW_HTTP": "true",
    "MEDPROOF_REDIS_URL": "redis://127.0.0.1:56379",
    "MEDPROOF_OIDC_ISSUER": "http://localhost:8180/realms/medproof-local",
    "MEDPROOF_OIDC_AUDIENCE": "medproof-api",
    "MEDPROOF_OIDC_ALLOW_HTTP": "true",
    "MEDPROOF_OIDC_CLIENT_ID": "medproof-web",
    "MEDPROOF_OIDC_REDIRECT_URI": "http://localhost:3000/auth/callback",
}
with Path(".env.sprint2").open("x") as f:
    for key, value in values.items():
        f.write(f"{key}={shlex.quote(value)}\n")
PY
fi
set -a
source .env.sprint2
set +a

case "${1:-}" in
  up)
    python3 - <<'PY'
import json, os
from pathlib import Path
directory = Path(".local/sprint2")
directory.mkdir(parents=True, exist_ok=True, mode=0o700)
realm = json.loads(Path("infrastructure/keycloak/medproof-local-realm.json").read_text())
realm["users"][0]["credentials"] = [{
    "type": "password", "value": os.environ["MEDPROOF_LOCAL_PASSWORD"], "temporary": False
}]
path = directory / "medproof-local-realm.json"
path.write_text(json.dumps(realm))
path.chmod(0o644)
PY
    docker compose --env-file .env.sprint2 -f compose.sprint2.yaml up -d --wait database redis
    docker compose --env-file .env.sprint2 -f compose.sprint2.yaml up -d keycloak
    for ((i=0; i<120; i++)); do
      if curl -fsS "$MEDPROOF_OIDC_ISSUER/.well-known/openid-configuration" >/dev/null 2>&1; then break; fi
      if (( i == 119 )); then echo "Keycloak did not become ready" >&2; exit 1; fi
      sleep 1
    done
    cargo run --locked -p medproof-api -- migrate
    docker compose --env-file .env.sprint2 -f compose.sprint2.yaml exec -T database \
      psql -X -v ON_ERROR_STOP=1 -U medproof -d medproof < infrastructure/keycloak/sprint2-seed.sql
    ;;
  run)
    cargo run --locked -p medproof-api &
    api_pid=$!
    trap 'kill "$api_pid" "${web_pid:-}" 2>/dev/null || true' EXIT INT TERM
    if [[ ! -d apps/web/node_modules ]]; then npm ci --prefix apps/web; fi
    npm run dev --prefix apps/web -- --hostname localhost --port 3000 &
    web_pid=$!
    wait "$web_pid"
    ;;
  verify)
    npm run test:e2e --prefix apps/web
    ;;
  down)
    docker compose --env-file .env.sprint2 -f compose.sprint2.yaml down
    ;;
  *)
    echo "Usage: bash scripts/sprint2-local.sh up|run|verify|down" >&2
    exit 2
    ;;
esac
