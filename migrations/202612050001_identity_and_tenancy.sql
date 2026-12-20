CREATE TABLE tenants (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(200) NOT NULL CHECK (btrim(name) <> ''),
    slug VARCHAR(100) NOT NULL UNIQUE CHECK (btrim(slug) <> ''),
    status VARCHAR(30) NOT NULL DEFAULT 'ACTIVE' CHECK (btrim(status) <> ''),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    oidc_issuer TEXT COLLATE "C" NOT NULL CHECK (btrim(oidc_issuer) <> ''),
    oidc_subject TEXT COLLATE "C" NOT NULL CHECK (btrim(oidc_subject) <> ''),
    email VARCHAR(255),
    status VARCHAR(30) NOT NULL DEFAULT 'ACTIVE' CHECK (btrim(status) <> ''),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (oidc_issuer, oidc_subject)
);

CREATE TABLE memberships (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants (id),
    user_id UUID NOT NULL REFERENCES users (id),
    role VARCHAR(50) NOT NULL CHECK (btrim(role) <> ''),
    status VARCHAR(30) NOT NULL DEFAULT 'ACTIVE' CHECK (btrim(status) <> ''),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (tenant_id, user_id),
    UNIQUE (tenant_id, id)
);

CREATE INDEX memberships_user_id_idx ON memberships (user_id);
