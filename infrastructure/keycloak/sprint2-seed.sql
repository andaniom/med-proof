INSERT INTO users (oidc_issuer, oidc_subject, email, status)
VALUES (
  'http://localhost:8180/realms/medproof-local',
  '5b6daafd-9e24-4d1f-8a41-72b897e3674c',
  'local-issuer@example.test',
  'ACTIVE'
)
ON CONFLICT (oidc_issuer, oidc_subject) DO NOTHING;
