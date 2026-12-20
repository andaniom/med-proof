#!/usr/bin/env python3
"""Run auth checks against an isolated local Compose project."""

import base64
from dataclasses import dataclass
import json
from pathlib import Path
import secrets
import subprocess
import tempfile
import time
import urllib.error
import urllib.parse
import urllib.request
import uuid


REPO = Path(__file__).resolve().parents[1]
REALM = "medproof-integration"
OTHER_REALM = f"{REALM}-foreign"
HOSTNAME = "http://keycloak:8080"
ISSUER = f"{HOSTNAME}/realms/{REALM}"
AUDIENCE = "medproof-integration-api"
CLIENT = "medproof-integration-client"
WRONG_AUDIENCE_CLIENT = "medproof-wrong-audience-client"
SHORT_CLIENT = "medproof-short-token-client"
SYNTHETIC_PASSWORD = "synthetic-local-fixture-password"
CLOCK_SKEW_SECONDS = 5
OPEN = urllib.request.build_opener(urllib.request.ProxyHandler({}))


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


@dataclass
class LocalStack:
    compose_file: Path
    project: str

    def compose(self, *args, capture=False, input_sql=None):
        return subprocess.run(
            ["docker", "compose", "-p", self.project, "-f", str(self.compose_file), *args],
            check=True,
            text=True,
            input=input_sql,
            stdout=subprocess.PIPE if capture else None,
        ).stdout

    def url(self, service):
        port = self.compose("port", service, "8080", capture=True).strip()
        require(port.startswith("127.0.0.1:"), f"{service} was not bound to loopback")
        return f"http://{port}"

    def psql(self, sql, *variables):
        return self.compose(
            "exec", "-T", "database", "psql", "-XqAt", "-v", "ON_ERROR_STOP=1",
            "-U", "medproof", "-d", "medproof", *variables, input_sql=sql, capture=True,
        )


def create_stack(directory):
    fixture = json.loads((REPO / "tests/fixtures/keycloak-realm.json").read_text(encoding="utf-8"))
    short_client = dict(
        fixture["clients"][0], clientId=SHORT_CLIENT, attributes={"access.token.lifespan": "3"}
    )
    fixture["clients"].append(short_client)
    realm_files = []
    for realm in (REALM, OTHER_REALM):
        path = directory / f"{realm}-realm.json"
        path.write_text(json.dumps(dict(fixture, realm=realm)), encoding="utf-8")
        path.chmod(0o644)
        realm_files.append(f"{path}:/opt/keycloak/data/import/{path.name}:ro")

    password = secrets.token_hex(24)
    port = [{"target": 8080, "published": "0", "host_ip": "127.0.0.1"}]
    compose = {
        "services": {
            "api": {
                "build": {"context": str(REPO), "dockerfile": "apps/api/Dockerfile"},
                "environment": {
                    "MEDPROOF_BIND_ADDRESS": "0.0.0.0:8080",
                    "MEDPROOF_OIDC_ISSUER": ISSUER,
                    "MEDPROOF_OIDC_AUDIENCE": AUDIENCE,
                    "MEDPROOF_OIDC_ALLOW_HTTP": "true",
                    "DATABASE_URL": f"postgresql://medproof:{password}@database:5432/medproof?sslmode=disable",
                },
                "ports": port,
            },
            "database": {
                "image": "postgres:16-alpine",
                "environment": {
                    "POSTGRES_DB": "medproof",
                    "POSTGRES_USER": "medproof",
                    "POSTGRES_PASSWORD": password,
                },
                "healthcheck": {
                    "test": ["CMD", "pg_isready", "-h", "127.0.0.1", "-U", "medproof"],
                    "interval": "2s",
                    "timeout": "2s",
                    "retries": 30,
                },
                "volumes": ["postgres_data:/var/lib/postgresql/data"],
            },
            "keycloak": {
                "image": "quay.io/keycloak/keycloak:26.8.2",
                "command": ["start-dev", "--import-realm"],
                "environment": {"KC_HOSTNAME": HOSTNAME},
                "ports": port,
                "volumes": realm_files,
            },
        },
        "volumes": {"postgres_data": {}},
    }
    path = directory / "compose.json"
    path.write_text(json.dumps(compose), encoding="utf-8")
    path.chmod(0o600)
    return LocalStack(path, f"medproof-auth-qa-{uuid.uuid4().hex[:12]}")


def request(url, *, data=None, authorization=()):
    req = urllib.request.Request(url, data=data)
    if data is not None:
        req.add_header("Content-Type", "application/x-www-form-urlencoded")
    if authorization:
        req.add_header("Authorization", authorization)
    try:
        response = OPEN.open(req, timeout=6)
    except urllib.error.HTTPError as error:
        response = error
    with response:
        return response.status, response.headers, response.read()


def wait_http(url, label):
    deadline = time.monotonic() + 150
    while time.monotonic() < deadline:
        try:
            if request(url)[0] == 200:
                return
        except (OSError, urllib.error.URLError):
            pass
        time.sleep(1)
    raise RuntimeError(f"{label} did not become ready")


def tokens(idp, user, client=CLIENT, realm=REALM):
    data = urllib.parse.urlencode({
        "grant_type": "password",
        "scope": "openid",
        "client_id": client,
        "username": user,
        "password": SYNTHETIC_PASSWORD,
    }).encode()
    status, _, body = request(f"{idp}/realms/{realm}/protocol/openid-connect/token", data=data)
    require(status == 200, f"Keycloak token issuance failed for fixture {user} ({status})")
    return json.loads(body)


def claims(token):
    segment = token.split(".")[1]
    return json.loads(base64.urlsafe_b64decode(segment + "=" * (-len(segment) % 4)))


def audiences(token_claims):
    audience = token_claims.get("aud", [])
    return [audience] if isinstance(audience, str) else audience


def seed_account(stack, token, status, stored_email=None):
    identity = claims(token)
    sql = """
INSERT INTO users (oidc_issuer, oidc_subject, status, email)
VALUES (:'issuer', :'subject', :'status', NULLIF(:'email', ''))
RETURNING id;
"""
    return stack.psql(
        sql, "-v", f"issuer={identity['iss']}", "-v", f"subject={identity['sub']}",
        "-v", f"status={status}", "-v", f"email={stored_email or ''}",
    ).strip()


def verify(api, label, expected_status, *, authorization=(), account=None, code=None, challenge=None,
           route="/auth/me"):
    status, headers, body = request(f"{api}/api/v1{route}", authorization=authorization)
    require(status == expected_status, f"{label}: expected HTTP {expected_status}, got {status}")
    require(headers.get("Cache-Control") == "no-store", f"{label}: missing no-store")
    require(headers.get("WWW-Authenticate") == challenge, f"{label}: unexpected challenge")
    envelope = json.loads(body)
    request_id = headers.get("X-Request-ID", "")
    require(str(uuid.UUID(request_id)) == request_id, f"{label}: invalid request ID")
    require(envelope["meta"]["request_id"] == request_id, f"{label}: mismatched request ID")
    require(envelope["success"] is (status == 200), f"{label}: invalid envelope")
    if status == 200:
        require("timestamp" in envelope["meta"], f"{label}: missing timestamp")
        require("error" not in envelope, f"{label}: unexpected error")
        if account is not None:
            require(envelope["data"] == account, f"{label}: wrong account fields")
    else:
        error = envelope["error"]
        require(error["code"] == code, f"{label}: wrong public error code")
        require(error["details"] == [] and "data" not in envelope, f"{label}: unexpected error detail")
    print(f"PASS {label}: HTTP {status}", flush=True)
    return envelope


def verify_auth(stack):
    stack.compose("up", "-d", "--wait", "--wait-timeout", "120", "database", "keycloak")
    stack.compose("build", "api")
    stack.compose("run", "--rm", "--no-deps", "api", "migrate")
    stack.compose("up", "-d", "--no-deps", "api")
    api = stack.url("api")
    idp = stack.url("keycloak")
    wait_http(f"{idp}/realms/{REALM}/.well-known/openid-configuration", "Keycloak fixture")
    wait_http(f"{api}/api/v1/health/ready", "MedProof API")

    valid_tokens = tokens(idp, "active-email")
    valid = valid_tokens["access_token"]
    nullable = tokens(idp, "active-null")["access_token"]
    inactive = tokens(idp, "inactive")["access_token"]
    unknown = tokens(idp, "unlinked")["access_token"]
    wrong_audience = tokens(idp, "active-email", WRONG_AUDIENCE_CLIENT)["access_token"]
    wrong_issuer = tokens(idp, "active-email", realm=OTHER_REALM)["access_token"]
    id_token = valid_tokens["id_token"]
    stored_email = "matching-email@example.test"
    require(claims(valid)["iss"] == ISSUER and AUDIENCE in audiences(claims(valid)), "Valid token fixture mismatch")
    require(claims(unknown).get("email") == stored_email, "Matching-email fixture mismatch")
    require(
        claims(wrong_audience)["iss"] == ISSUER and AUDIENCE not in audiences(claims(wrong_audience)),
        "Wrong-audience token fixture mismatch",
    )
    require(
        claims(wrong_issuer)["iss"] == f"{HOSTNAME}/realms/{OTHER_REALM}"
        and AUDIENCE in audiences(claims(wrong_issuer)),
        "Wrong-issuer token fixture mismatch",
    )
    require(
        claims(id_token)["iss"] == ISSUER and AUDIENCE in audiences(claims(id_token))
        and claims(id_token).get("typ") != "Bearer",
        "ID token fixture mismatch",
    )
    account = {"id": seed_account(stack, valid, "ACTIVE", stored_email), "email": stored_email}
    blank = {"id": seed_account(stack, nullable, "ACTIVE"), "email": None}
    seed_account(stack, inactive, "INACTIVE")

    verify(api, "public liveness", 200, route="/health/live")
    verify(api, "public readiness", 200, route="/health/ready")
    verify(api, "linked local account", 200, authorization=f"Bearer {valid}", account=account)
    verify(api, "nullable stored email", 200, authorization=f"Bearer {nullable}", account=blank)
    for label, authorization in (("missing bearer", ()), ("unsupported scheme", "Basic synthetic")):
        verify(api, label, 401, authorization=authorization, code="AUTHENTICATION_REQUIRED", challenge="Bearer")

    signing_input, signature = valid.rsplit(".", 1)
    tampered = f"{signing_input}.{'B' if signature[0] == 'A' else 'A'}{signature[1:]}"
    expired = tokens(idp, "active-email", SHORT_CLIENT)["access_token"]
    require(0 < claims(expired)["exp"] - claims(expired)["iat"] <= 5, "Short-lived token fixture mismatch")
    verify(api, "short-lived token before expiry", 200, authorization=f"Bearer {expired}", account=account)
    for label, token in (
        ("malformed bearer", "malformed"),
        ("invalid signature", tampered),
        ("wrong issuer", wrong_issuer),
        ("wrong audience", wrong_audience),
        ("ID token", id_token),
    ):
        verify(
            api, label, 401, authorization=f"Bearer {token}", code="AUTHENTICATION_REQUIRED",
            challenge='Bearer error="invalid_token"',
        )
    unknown_body = verify(
        api, "unlinked account with matching email", 403, authorization=f"Bearer {unknown}",
        code="ACCOUNT_ACCESS_DENIED",
    )
    inactive_body = verify(
        api, "inactive account", 403, authorization=f"Bearer {inactive}", code="ACCOUNT_ACCESS_DENIED",
    )
    require(unknown_body["error"] == inactive_body["error"], "Account denial responses differ")

    time.sleep(max(0, claims(expired)["exp"] + CLOCK_SKEW_SECONDS + 2 - time.time()))
    verify(
        api, "expired token", 401, authorization=f"Bearer {expired}", code="AUTHENTICATION_REQUIRED",
        challenge='Bearer error="invalid_token"',
    )
    valid = tokens(idp, "active-email")["access_token"]
    verify(api, "fresh control after expiration", 200, authorization=f"Bearer {valid}", account=account)

    stack.compose("stop", "database")
    verify(api, "account database unavailable", 503, authorization=f"Bearer {valid}", code="AUTHENTICATION_UNAVAILABLE")
    stack.compose("start", "database")
    wait_http(f"{api}/api/v1/health/ready", "PostgreSQL recovery")
    verify(api, "account database recovered", 200, authorization=f"Bearer {valid}", account=account)

    stack.compose("stop", "keycloak")
    stack.compose("restart", "api")
    api = stack.url("api")
    wait_http(f"{api}/api/v1/health/ready", "API restart with Keycloak stopped")
    verify(api, "cold verifier keys unavailable", 503, authorization=f"Bearer {valid}", code="AUTHENTICATION_UNAVAILABLE")
    stack.compose("start", "keycloak")
    idp = stack.url("keycloak")
    wait_http(f"{idp}/realms/{REALM}/.well-known/openid-configuration", "Keycloak recovery")
    verify(api, "verifier recovered", 200, authorization=f"Bearer {valid}", account=account)

    api_logs = stack.compose("logs", "--no-color", "api", capture=True)
    db_env = json.loads(stack.compose_file.read_text(encoding="utf-8"))["services"]["database"]["environment"]
    observed_tokens = (
        valid_tokens["access_token"], valid, nullable, inactive, unknown, wrong_audience,
        wrong_issuer, id_token, tampered, expired,
    )
    private_claims = {
        value
        for token in observed_tokens
        for key in ("email", "sub")
        if (value := claims(token).get(key))
    }
    secrets_to_check = (*observed_tokens, *private_claims, stored_email, SYNTHETIC_PASSWORD, db_env["POSTGRES_PASSWORD"])
    require("/api/v1/auth/me" in api_logs, "Expected authentication request logs")
    require(not any(value in api_logs for value in secrets_to_check), "Sensitive fixture data appeared in API logs")
    print("PASS API log redaction", flush=True)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="medproof-auth-qa-") as temporary:
        local_stack = create_stack(Path(temporary))
        try:
            verify_auth(local_stack)
        finally:
            local_stack.compose("down", "--volumes", "--rmi", "local", "--remove-orphans")
