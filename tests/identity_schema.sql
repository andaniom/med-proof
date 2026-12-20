\set ON_ERROR_STOP on

BEGIN;

-- PostgreSQL requires a regular child table to test a reference to a regular table.
CREATE TABLE medproof_membership_scope_assertion (
    tenant_id UUID NOT NULL,
    membership_id UUID NOT NULL,
    FOREIGN KEY (tenant_id, membership_id) REFERENCES memberships (tenant_id, id)
);

DO $test$
DECLARE
    primary_user UUID;
    tenant_a UUID;
    tenant_b UUID;
    membership_a UUID;
BEGIN
    INSERT INTO users (oidc_issuer, oidc_subject)
    VALUES ('https://id.example.test/realms/a', 'synthetic-subject')
    RETURNING id INTO primary_user;

    INSERT INTO users (oidc_issuer, oidc_subject)
    VALUES
        ('https://id.example.test/realms/b', 'synthetic-subject'),
        ('https://id.example.test/realms/a', 'Synthetic-subject');

    BEGIN
        INSERT INTO users (oidc_issuer, oidc_subject)
        VALUES ('https://id.example.test/realms/a', 'synthetic-subject');
        RAISE EXCEPTION 'Duplicate issuer and subject accepted';
    EXCEPTION WHEN unique_violation THEN
        NULL;
    END;

    INSERT INTO tenants (name, slug)
    VALUES ('Synthetic tenant A', 'qa-' || gen_random_uuid())
    RETURNING id INTO tenant_a;

    INSERT INTO tenants (name, slug)
    VALUES ('Synthetic tenant B', 'qa-' || gen_random_uuid())
    RETURNING id INTO tenant_b;

    INSERT INTO memberships (tenant_id, user_id, role)
    VALUES (tenant_a, primary_user, 'QA_FIXTURE')
    RETURNING id INTO membership_a;

    INSERT INTO memberships (tenant_id, user_id, role)
    VALUES (tenant_b, primary_user, 'QA_FIXTURE');

    BEGIN
        INSERT INTO memberships (tenant_id, user_id, role)
        VALUES (tenant_a, primary_user, 'QA_FIXTURE');
        RAISE EXCEPTION 'Duplicate tenant and user membership accepted';
    EXCEPTION WHEN unique_violation THEN
        NULL;
    END;

    BEGIN
        INSERT INTO memberships (tenant_id, user_id, role)
        VALUES (gen_random_uuid(), primary_user, 'QA_FIXTURE');
        RAISE EXCEPTION 'Membership with an unknown tenant accepted';
    EXCEPTION WHEN foreign_key_violation THEN
        NULL;
    END;

    INSERT INTO medproof_membership_scope_assertion (tenant_id, membership_id)
    VALUES (tenant_a, membership_a);

    BEGIN
        INSERT INTO medproof_membership_scope_assertion (tenant_id, membership_id)
        VALUES (tenant_b, membership_a);
        RAISE EXCEPTION 'Membership referenced from the wrong tenant';
    EXCEPTION WHEN foreign_key_violation THEN
        NULL;
    END;
END
$test$;

ROLLBACK;
