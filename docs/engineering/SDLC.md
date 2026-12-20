# MedProof engineering workflow and SDLC

The primary Codex chat owns delivery. It uses project-scoped specialists when delegation is authorized. Keep product scope tied to the PRD and implementation backlog. The team follows the roles and parallel execution guidance in the 09:01 proposal and includes a UI/UX designer for the user journeys and interface requirements in PRD §§6 and 13. [Product baseline](<../../ChatGPT-Ide Project Rust Web3-20261205-0853.md>) · [Engineering workflow proposal §§3–11 and recommended sequence](<../../ChatGPT-Ide Project Rust Web3-20261205-0901.md>)

## Roles and ownership

| Role | Owns | Handoff |
| --- | --- | --- |
| Engineering Orchestrator | Request scope, acceptance criteria, assignments, integration, final verification and status | Integrated diff, criterion outcomes, and open items |
| [Solution Architect](../../.codex/agents/solution-architect.toml) | Design proposals, contract boundaries, schema constraints, and assigned ADRs | Interfaces, migration sequence, compatibility decisions, and verification criteria |
| [UI/UX Designer](../../.codex/agents/ui-ux-designer.toml) | User journeys, interaction and visual design, accessibility, and assigned design artifacts | Flow and screen references, component and token mapping, states, and UI acceptance criteria |
| [Frontend Engineer](../../.codex/agents/frontend-engineer.toml) | Assigned Next.js routes, shadcn/ui components, typed API integration, and frontend tests | Implemented flows, endpoint mapping, and browser and build evidence |
| [Rust Backend Engineer](../../.codex/agents/rust-backend.toml) | Assigned Rust modules, backend tests, migrations, and API contract edits | Changed files, behavior by criterion, test results, and migration notes |
| [QA Engineer](../../.codex/agents/qa-engineer.toml) | Acceptance and regression verification, plus assigned test files and fixtures | Criterion verdicts, execution output, and coverage gaps |
| [Security and Privacy Engineer](../../.codex/agents/security-engineer.toml) | Independent defensive review of authentication, privacy, tenant access, and keys | Severity-ranked findings, remediation, and security verdict |

The assignment names the exact files or directories each writer owns and the contracts it consumes. The orchestrator orders shared schema and API decisions before dependent implementation. QA can draft acceptance cases while backend work runs when their file ownership is disjoint. Independent reviewers work from the resulting diff and the agreed criteria. File ownership is an orchestration rule. Tool permissions are inherited from the active Codex session.

## Delivery stages

| Stage | Work and exit evidence |
| --- | --- |
| 1. Intake and analysis | Identify the epic and backlog references, user-visible behavior, scope, dependencies, and risk. Inspect the repository and trace the normal execution path. Give each acceptance criterion a test or observable result. |
| 2. Design and planning | Trace the impact across API, schema, tenant isolation, and failure recovery. Include the UI/UX handoff for user-facing changes. Record material decisions. Map the criteria to a phase checklist and assign one writer per file, with input, output, dependencies, and verification for each assignment. |
| 3. Implementation | Make the smallest usable change that satisfies the agreed criteria. Preserve compatibility and unrelated edits. Add or update applicable tests, migrations, and API documentation. |
| 4. Integration and review | Integrate the assigned changes and inspect the actual diff. Check compatibility and failure handling. Have a reviewer independent of the implementation review the relevant diff. Review implemented user-facing changes against the design handoff. Include a security review for identity, authorization, tenant data, patient sharing, public verification, or cryptography. Resolve critical and high findings and verify the fixes. |
| 5. QA and CI | Run the relevant commands below and record pass, fail, or pending for each criterion. Verify migration behavior on an isolated PostgreSQL database when schema changes are included. Check hosted CI when the change is published. |
| 6. Handoff and release | Report scope, compatibility, data changes, test results, and operational implications. For an authorized PR or release, include migration order, rollback, and target smoke checks where applicable. Record post-release smoke results and follow-up work when deployment is in scope. |

### UI/UX handoff

The designer identifies the target role, primary task, and flow or screen references. Capture responsive layout, content hierarchy, real shadcn/ui component and design token mapping, and applicable loading, empty, error, denied, and success states. Specify keyboard and focus behavior, labels, validation feedback, and how users distinguish statuses without relying on color. Record the API and permission dependencies behind each screen action and mark pending endpoints before implementation.

The Frontend Engineer owns the assigned application code and wires the supported flow to the real API. The designer reviews the implementation against the handoff. QA verifies the flow at representative viewport sizes and checks keyboard behavior, readable states, and API-driven outcomes.

## Task and handoff records

Use the [MedProof sprint board](SPRINTS.md) for sprint scope, assignments, carryover, and closeout reports.

Track phases as `BACKLOG` → `TRIAGED` → `ANALYSIS` → `DESIGN` → `READY` → `IN_PROGRESS` → `REVIEW` → `QA` → `DONE`. Reopen work at the appropriate stage when a check or review fails. Use `BLOCKED` with a specific cause, owner, and unblock condition. Use `APPROVAL_REQUIRED` only when a requested action requires authorization under the current session or target permissions. Mark `DONE` when every mandatory criterion is evidenced in its required environment.

Each task record includes an epic and task ID, business outcome, priority, source sections, owner, scope and file ownership, dependencies, acceptance criteria, test plan, security impact, and status. Each handoff includes changed files, criterion verdicts, commands and results, compatibility or migration notes, and unresolved risks. Use the repository for durable decisions and the active chat to coordinate current work.

## Quality checks

- Run Rust formatting, Clippy, tests, and the locked build for Rust changes. Use [Rust CI](../../.github/workflows/rust.yml) for the exact commands and [README](../../README.md) for the local setup.
- Verify the defined response envelope, status codes, and OpenAPI contract for API changes. Verify permitted and denied cases for authenticated and tenant-scoped endpoints.
- For migrations, exercise a fresh database and the supported upgrade path when applicable. Verify constraints, repeat invocation, and the recovery or rollback plan before applying changes to a shared target.
- Use synthetic fixtures. Keep review evidence and logs free of secrets and patient data. Validate document privacy, key custody, and public response scope for changes that affect them.
- Record local, hosted CI, target, and production outcomes separately. Use pending evidence when an environment or check is unavailable.

## Skills and integrations

Reuse the installed Superpowers skills for planning, systematic debugging, and verification before completion. The repository owns role definitions, handoffs, and MedProof-specific checks. Rust CI provides executable quality checks. GitHub and Slack support authorized PR and communication workflows when the repository or channel is identified.

Use **UI UX Pro Max** (`ui-ux-pro-max`) for product design and stack guidance on dashboards, forms, data tables, and other application flows. Use **`design-taste-frontend`** for visual direction and review on landing pages and marketing redesigns. Both feed the same MedProof design handoff and component system.
