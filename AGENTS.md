# MedProof engineering guidance

MedProof is a multi-tenant healthcare document trust platform. Use the product PRD, system design, ERD, API contract, and backlog in the [08:53 product baseline](<ChatGPT-Ide Project Rust Web3-20261205-0853.md>) to ground requirements. Check the [foundation assessment](docs/FOUNDATION.md) for current decisions and implementation status.

## Orchestration

- The primary Codex chat is the engineering orchestrator. Own intake, scope, assignments, integration, and the final evidence report.
- Follow the [engineering workflow and SDLC](docs/engineering/SDLC.md). Translate scope into an epic, acceptance criteria, and a phase checklist. Inspect the relevant code, callers, configuration, and tests before editing.
- When delegation is authorized, assign independent work to the named roles in `.codex/agents/`. Specify inputs, expected outputs, allowed file edits, and dependencies. Resolve shared contracts and migrations before dispatching their dependents.
- Preserve unrelated changes. Give each file or migration one write owner at a time. The orchestrator integrates the work and verifies the resulting diff and relevant checks.
- Reuse installed Superpowers skills for planning, debugging, and verification when applicable. The repository workflow defines MedProof-specific gates.

## Product and verification

- Keep REST endpoints aligned with the standard response envelope and the OpenAPI contract.
- Apply the UI/UX design handoff to user-facing changes. Use real shadcn/ui components, specify responsive and accessible behavior, and ship features against working endpoints.
- Use Keycloak for identity, PostgreSQL for domain state, MinIO or S3 for private document bytes, Kafka for synchronization events, and Redis for ephemeral state. Verify tenant ownership at service and storage boundaries. Keep patient data, raw document hashes, and private keys off-chain. Keep credentials and patient data out of logs, test fixtures, and handoffs.
- Run focused tests and the applicable checks from [Rust CI](.github/workflows/rust.yml). Record commands, outcomes, and execution environment. Track local, hosted CI, target, and production evidence separately.
- Use existing authorization for in-scope local work. Reserve external posts, publishing, and shared-environment mutations for explicitly authorized actions.

<claude-mem-context>
# Memory Context

# [med-proof] recent context, 2026-12-20 2:01pm GMT+7

No previous sessions found.
</claude-mem-context>
