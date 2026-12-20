# MedProof foundation assessment

The workspace contained two source exports and `AGENTS.md`. Application code, a database schema, Git metadata, and CI configuration are greenfield. Phase numbers in this plan follow the implementation backlog §4. The broader product milestones are in PRD §16. [08:53 product and engineering baseline](<../ChatGPT-Ide Project Rust Web3-20261205-0853.md>)

## Architecture and data review

| Area | Decision for the next implementation | Source |
| --- | --- | --- |
| Runtime and repository | Start with an Axum and Tokio modular monolith under `apps/api`. Add `apps/worker`, domain crates, and `apps/web` when their first vertical slices are wired. Keep provider code behind the domain interfaces once there are real adapters. | System design §§1, 3–7 |
| Database and migration | Use SQLx with PostgreSQL. Start versioned SQL migrations with the identity and tenancy schema. Define a least-privilege application role separately from the migration role before deploying to a shared environment. | ERD §§2.1–2.2 and backlog §§4–5 |
| Identity and tenant scope | Validate Keycloak tokens for the configured issuer and audience. Map the stable issuer and subject to an internal account. Resolve the requested tenant against active memberships. Keep tenant IDs on tenant-owned rows, use composite foreign keys, and test denied access across tenants. | PRD §17.4, system design §11, ERD §2.1, and API contract §3.2 |
| Document storage and audit | Keep PDF bytes in private MinIO or S3 and store metadata in PostgreSQL. Enforce issued-version immutability in both data and object storage. Assign authorized writers to append-only events, and keep patient data and credentials out of audit payloads. | PRD §§10, 12 and 19, system design §11, and ERD §2.1 |
| Signing and verification | Define what bytes each provider signs. Hash the final artifact after embedded PDF signing. Preserve historical public keys for verification and track integrity, signature trust, lifecycle, and anchoring as separate results. Clarify whether uploaded bytes and known document IDs use the same verification operation before freezing that contract. | PRD §§7 and 17, system design §§8–9, and API contract §3.6 |
| Async work | Define durable job states, idempotency, and retries with the first worker. Use Kafka for integration and synchronization events, Redis for ephemeral rate limits or caching, and PostgreSQL as the source of durable workflow state. Write the corresponding outbox entry in the same database transaction as the state change. | System design §§3.3 and 10 |
| Solana and privacy | Define a randomized, domain-separated commitment and independent proof format before choosing the Solana anchoring mechanism. Keep patient information, document bytes, and raw document hashes off-chain. Document issuer trust policy and restrict public verification to deliberately public information. | PRD §§8 and 19–22 and system design §11 |
| Local storage distribution | Build MinIO from the upstream October 2025 security release. The community repository is archived. Select and qualify a supported MinIO or S3 deployment before hosted use. | [MinIO security release](https://github.com/minio/minio/releases/tag/RELEASE.2025-10-15T17-29-55Z), [upstream repository](https://github.com/minio/minio) |

The ERD draft already uses tenant-qualified references from documents to issuers and from versions to documents. Extend that pattern to document signature providers and related tables. The sample SQL leaves `document_signatures.provider_id` without a foreign key. Define provider ownership and scope before adding that relationship. Replace the draft local password field with Keycloak identity mapping in the initial schema. Model consent expiration, revocation, and retention when those workflows have a concrete policy.

The first migration stores each Keycloak identity as an exact issuer and subject pair. Email is optional profile metadata and account lookup uses the pair. Tenant membership requires valid tenant and account references and a nonempty role with no default. Membership status supports the later active-membership check. TASK-110 defines recognized role codes and permissions.

External signature provider capabilities, production object storage, key custody, public trust policy, and data retention remain open product or deployment decisions. These affect the later document and provider slices.

## EPIC-001 · Repository foundation

Backlog §4, Phase 0 requires the API and web to start locally, migrations to run, probes to work, and CI to run formatting, linting, and tests.

- [x] Initialize the locked Rust workspace, Axum API, response envelope, and correlation IDs under API contract §3.1. Provide a validated OpenAPI 3.1 document.
- [x] Run formatting, Clippy, and the HTTP contract tests locally.
- [x] Verify the Compose stack against PostgreSQL outage and recovery and a private MinIO object round-trip.
- [x] Add the first SQLx migration with the identity and tenancy schema and verify repeat application against PostgreSQL.
- [ ] Start the Next.js application with real shadcn/ui and a wired product flow.
- [x] Add a GitHub Actions workflow for formatting, Clippy, tests, and the locked build.
- [ ] Verify the workflow on GitHub after publishing the first commit.

EPIC-101 and EPIC-102 cover Keycloak authentication and tenant isolation. The later product pilot exercises issuer registration, immutable PDF issuance, signing, anchoring, and public verification with synthetic data.

The primary Codex chat coordinates project specialists through the repository SDLC, including a UI/UX handoff for the Next.js slice. Use deterministic local checks first and record hosted CI evidence when it is available. [MedProof SDLC](engineering/SDLC.md) · [09:01 engineering workflow proposal](<../ChatGPT-Ide Project Rust Web3-20261205-0901.md>)

## Implementation status

As of December 5, 2026, the public MedProof repository is configured as `origin` and the foundation files are local. The Rust CI workflow targets pull requests and pushes to the GitHub default branch, `main`. The local checkout still has its initial `master` branch and has no commits. Hosted CI verification begins after the first push to `main`. [GitHub repository](https://github.com/andaniom/med-proof) · [Rust CI workflow](../.github/workflows/rust.yml)

## Local verification

The packaged migration command ran twice against a fresh local Compose PostgreSQL database and left one successful SQLx history record. The schema assertions passed identity uniqueness, valid memberships, orphan rejection, and tenant-qualified foreign keys. The rebuilt API returned HTTP 200 on both health probes. Keycloak token validation and application-level tenant isolation remain Phase 1 work.

The subsequent [Sprint 1 verification](engineering/sprints/2026-12-sprint-01.md) adds Keycloak bearer validation and active account lookup. Application-level tenant authorization remains open under TASK-110 through TASK-112. See the sprint record for environment-specific evidence.

Actionlint 1.7.12 validated the workflow. Running its commands in the declared Linux Rust image passed formatting, Clippy, all four tests, and the locked build.

Rust 1.96.1 passed formatting, Clippy with warnings denied, and all four HTTP contract tests. The OpenAPI 3.1 validator passed. Docker Compose built and started the three services. PostgreSQL shutdown and recovery changed API readiness from HTTP 200 to 503 and back to 200. Liveness stayed at HTTP 200. The MinIO test wrote and read a synthetic object over authenticated S3 and received HTTP 403 for an anonymous read. These results cover local development.
