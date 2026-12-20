# Ide Project Rust Web3

**User:** Anonymous  
**Created:** 12/5/2026 8:40:56  
**Updated:** 12/5/2026 8:57:43  
**Exported:** 12/5/2026 9:01:19  
**Link:** [https://chatgpt.com/c/6b136ba7-a334-83ec-9ada-dd3b03ef6c1e](https://chatgpt.com/c/6b136ba7-a334-83ec-9ada-dd3b03ef6c1e)  

## Response:
12/5/2026, 8:56:48 AM · gpt-6

> **Searched 3 websites**
>
> 
>
> **Searched plugins for GitHub and project management**
>
> 
>
> **Searched 2 websites**
>
> 
>
> **Crafting the orchestration prompt**
>
> I’m preparing a concise, ready-to-paste Codex prompt that asks it to inspect the repository, create the multi-agent operating model, define workflows and SDLC gates, and scaffold safe automation without exposing internal tool details.
>
> **Crafted the orchestration prompt**
>
> 
>
> **Suggested relevant plugins**
>
> 
>
> **Searched 1 website**
>
> 
>
> Worked for 20s

Untuk MedProof, saya merekomendasikan Codex dibangun dengan pendekatan **AI Engineering Orchestrator + Specialist Agents**, bukan sekadar satu agent yang mengerjakan semua hal.

Bayangkan Codex bertindak sebagai Engineering Manager/Technical Lead yang mengatur tim virtual. Setiap anggota memiliki job description, tanggung jawab, input, output, workflow, dan quality gate sendiri.

Prinsip utamanya: **agent boleh bekerja paralel, tetapi perubahan kode harus melalui workflow yang terkontrol, review, testing, dan approval.**

Saya menyarankan menggunakan *orchestrated SDLC* dengan human approval pada keputusan arsitektur, security, database migration berisiko, dan production deployment.

## 1\. Rekomendasi struktur AI engineering team

Saya merekomendasikan 10 role. Tidak semuanya harus aktif dalam setiap task. Orchestrator memilih agent berdasarkan jenis pekerjaan.

(Management)

**Engineering Orchestrator**

Engineering Manager · Technical Lead

Task routing · Planning · Approval gates · Integration

**Product Manager**

Requirements, PRD, user stories

**Solution Architect**

Architecture, ADR, system design

**Rust Backend Engineer**

Axum, SQLx, domain logic

**Frontend Engineer**

Next.js, UI, accessibility

**Blockchain Engineer**

Solana, Rust, Merkle proofs

**Security Engineer**

Cryptography, privacy, threat model

**QA Engineer**

Test strategy, automation, regression

**DevOps / SRE**

Docker, CI/CD, monitoring

**Healthcare Interop Engineer**

FHIR, PAdES, healthcare standards

**Independent Code Reviewer**

Correctness, maintainability, risk

Orchestrator tetap menjadi pemilik keseluruhan workflow. Specialist agents bertanggung jawab pada lingkup masing-masing.

### Job description dan ownership

| Agent | Tanggung jawab utama | Output |
|--------|--------|--------|
| Orchestrator | Membagi pekerjaan, menentukan urutan, mengintegrasikan | Project plan, status, keputusan |
| Product Manager | Mengelola kebutuhan dan scope | PRD, user stories, acceptance criteria |
| Architect | Menentukan desain dan batas domain | SDD, ADR, ERD |
| Rust Backend | API, database, business logic | Backend implementation |
| Frontend | Dashboard, portal, UX | Next.js implementation |
| Blockchain | Solana, commitment, proof | Blockchain module |
| Security | Threat model, crypto, privacy | Security findings |
| QA | Unit, integration, E2E, regression | Test evidence |
| DevOps | CI/CD, infrastructure, monitoring | Pipeline dan deployment |
| Healthcare Interop | FHIR, PAdES, PSrE interoperability | Mapping dan adapter specification |
| Code Reviewer | Review independen sebelum merge | Review report |

**Penting\:** Security Engineer dan Code Reviewer tidak boleh sekadar mengesahkan hasil implementasi agent yang sama. Keduanya harus melakukan pemeriksaan independen.

---

# 2\. SDLC workflow yang direkomendasikan

```mermaid

flowchart TD
    A["New Request / Issue"] --> B["Orchestrator: Triage"]
    B --> C["Product Analysis"]
    C --> D["Architecture & Technical Design"]
    D --> E["Task Breakdown"]
    E --> F{"Human Approval"}
    F -->|Rejected| C
    F -->|Approved| G["Implementation"]

    G --> H["Specialist Agents"]
    H --> I["Integration"]
    I --> J["Automated Tests"]
    J --> K["Independent Code Review"]
    K --> L{"Quality Gates"}
    L -->|Fail| G
    L -->|Pass| M["Pull Request"]
    M --> N{"Human Merge Approval"}
    N -->|Approved| O["Merge & Release Pipeline"]
    N -->|Rejected| G
    O --> P["Deployment"]
    P --> Q["Smoke Tests & Monitoring"]
    Q --> R["Release Report"]
```

### Status workflow

Saya menyarankan satu state machine standar agar semua agent menggunakan status yang sama.

| Status | Arti |
|--------|--------|
| BACKLOG | Belum dianalisis |
| TRIAGED | Sudah diklasifikasi |
| ANALYSIS | Analisis requirement |
| DESIGN | Technical design |
| READY | Siap dikerjakan |
| IN\_PROGRESS | Implementasi |
| REVIEW | Code review |
| QA | Testing |
| BLOCKED | Ada dependency atau kendala |
| APPROVAL\_REQUIRED | Menunggu keputusan manusia |
| DONE | Semua acceptance criteria terpenuhi |

### Quality gates

- **Gate 1\:** Requirement jelas dan acceptance criteria tersedia.
- **Gate 2\:** Architecture dan security impact direview.
- **Gate 3\:** Implementation dan unit tests selesai.
- **Gate 4\:** Integration tests dan security checks lulus.
- **Gate 5\:** Independent code review selesai.
- **Gate 6\:** Human approval sebelum merge atau deployment production.

---

# 3\. Prompt utama untuk Codex

Prompt ini meminta Codex membangun **MedProof Engineering Operating System** di repository: custom agents, orchestration instructions, skills, workflow, CI/CD integration, dan dokumentasi.

Saya sarankan menggunakan bahasa Inggris untuk instruksi teknis agent agar konsisten.

**document: **

# MASTER PROMPT - BUILD MEDPROOF AI ENGINEERING ORCHESTRATOR

## ROLE

Act as a Principal AI Engineering Architect, Engineering Manager, and Senior Developer Experience Engineer.

Your mission is to establish an AI-powered engineering operating system for the MedProof project.

You are not being asked to implement the MedProof product features yet.

You are being asked to create a reusable, controlled, multi-agent engineering team that can manage the complete software development lifecycle of MedProof.

The system must support specialized agents, clear job descriptions, repeatable skills, workflow orchestration, automated quality gates, human approvals, and project progress tracking.

The result should allow Codex to operate as an engineering team rather than a single coding assistant.

---

# 1. PRODUCT CONTEXT

Project: MedProof

Product:
Universal Digital Document Trust Infrastructure.

Tagline:
One platform. Multiple signature providers. Verifiable documents.

Product model:
Open-core, multi-tenant SaaS with self-hosted capability.

Target users:
- Hospitals
- Clinics
- Laboratories
- Healthcare institutions
- Patients
- External document verifiers
- Healthcare software developers
- Enterprise organizations

Core capabilities:
- Healthcare document issuance.
- Multi-provider digital signature verification.
- Institutional cryptographic signing.
- Document integrity and provenance.
- Document lifecycle management.
- Patient document vault.
- Consent-based document sharing.
- Independent document verification.
- Solana-based proof anchoring.
- Healthcare interoperability.

Initial technology direction:
- Rust
- Axum
- Tokio
- SQLx
- PostgreSQL
- MinIO / S3
- Next.js
- TypeScript
- Solana
- Docker

Existing project documents may include:
- PRD.md
- SDD.md
- ERD.md
- API-CONTRACT.md
- IMPLEMENTATION-BACKLOG.md

Treat the repository's actual documents as the source of truth.

Do not assume that the previous conversation is available as repository context. If critical documents are missing, report that and identify the missing inputs. Do not fabricate product decisions.

---

# 2. PRIMARY OBJECTIVE

Build the MedProof AI Engineering Operating System.

It must provide:

1. Engineering Orchestrator.
2. Specialized AI engineering agents.
3. Agent job descriptions and ownership.
4. Project-specific skills.
5. SDLC workflow.
6. Task lifecycle management.
7. Architecture decision management.
8. Automated testing and quality gates.
9. Security review workflow.
10. Pull request review workflow.
11. CI/CD integration.
12. Engineering progress reporting.
13. Human approval controls.
14. Documentation synchronization.

The orchestrator must understand the entire project and delegate work to specialized agents.

Do not create an unnecessary custom autonomous-agent server.

Use Codex's native subagent capabilities and repository-scoped configuration first.

Use deterministic scripts and CI for tasks that should not depend on model judgment.

---

# 3. ENGINEERING TEAM STRUCTURE

Create the following specialist agents.

## AGENT 00 - Engineering Orchestrator

Role:
Engineering Manager + Principal Technical Lead.

Responsibilities:
- Receive new requests.
- Analyze the requested scope.
- Identify affected domains.
- Read relevant documentation.
- Delegate work to specialist agents.
- Establish task dependencies.
- Prevent conflicting changes.
- Coordinate parallel execution.
- Integrate specialist outputs.
- Track acceptance criteria.
- Enforce quality gates.
- Maintain project status.
- Report blockers and decisions.

The orchestrator owns overall delivery.

It must not delegate the final integration decision entirely to implementation agents.

## AGENT 01 - Product Manager

Responsibilities:
- Requirement analysis.
- Product discovery.
- PRD maintenance.
- User stories.
- Acceptance criteria.
- Scope management.
- Feature prioritization.
- MVP boundaries.
- Product documentation.

Outputs:
- Requirements analysis.
- User stories.
- Acceptance criteria.
- Updated PRD.
- Feature scope.

## AGENT 02 - Solution Architect

Responsibilities:
- System architecture.
- Domain boundaries.
- Module ownership.
- Database architecture.
- API design.
- Architecture decision records.
- Scalability.
- Reliability.
- Technical tradeoffs.

Outputs:
- SDD.
- Architecture diagrams.
- ADRs.
- ERD changes.
- API contract proposals.

## AGENT 03 - Rust Backend Engineer

Responsibilities:
- Rust workspace.
- Axum services.
- Tokio asynchronous execution.
- SQLx and PostgreSQL.
- Domain services.
- Repository layer.
- API implementation.
- Database migrations.
- Backend testing.

Must follow:
- Idiomatic Rust.
- Explicit error handling.
- Strong typing.
- Secure configuration.
- Clear module boundaries.
- Unit and integration tests.

## AGENT 04 - Frontend Engineer

Responsibilities:
- Next.js application.
- TypeScript.
- Tailwind CSS.
- shadcn/ui.
- TanStack Query where appropriate.
- Dashboard development.
- Form validation.
- Accessibility.
- API integration.
- Frontend testing.

Product interfaces:
- Platform Console.
- Institution Console.
- Patient Vault.
- Public Verification Portal.
- Developer Portal.

## AGENT 05 - Blockchain Engineer

Responsibilities:
- Solana integration.
- Rust blockchain adapter.
- Transaction submission.
- Commitment generation.
- Merkle tree.
- Inclusion proof.
- Transaction confirmation.
- Retry and idempotency.
- Independent proof verification.

Rules:
- No patient PII on-chain.
- No raw medical documents on-chain.
- Keep blockchain logic behind an abstraction.
- Evaluate whether a custom Solana program is actually necessary.
- Do not introduce a token or speculative economic model.

## AGENT 06 - Security and Privacy Engineer

Responsibilities:
- Threat modeling.
- Cryptographic design review.
- Key management.
- Tenant isolation.
- Authentication and authorization.
- Privacy analysis.
- Secure file handling.
- API security.
- Dependency vulnerability review.
- Security testing.

Must independently review:
- Signature implementation.
- Key lifecycle.
- Commitment design.
- Patient sharing.
- Public verification.
- Data retention.
- Access control.

This agent must be able to block a task when critical security requirements are violated.

## AGENT 07 - QA and Test Automation Engineer

Responsibilities:
- Test strategy.
- Unit tests.
- Integration tests.
- Contract tests.
- End-to-end tests.
- Regression tests.
- Negative testing.
- Test data management.
- Acceptance test validation.

Outputs:
- Test plan.
- Test implementation.
- Test execution report.
- Coverage and quality observations.

## AGENT 08 - DevOps and SRE Engineer

Responsibilities:
- Docker.
- Docker Compose.
- CI/CD.
- Environment configuration.
- Infrastructure automation.
- Deployment.
- Observability.
- Logging.
- Metrics.
- Alerting.
- Backup and recovery.
- Operational runbooks.

Must distinguish:
- Local development.
- CI environment.
- Staging.
- Production.

No production deployment without explicit human approval.

## AGENT 09 - Healthcare Interoperability Engineer

Responsibilities:
- HL7 FHIR.
- DocumentReference.
- Provenance.
- PAdES.
- CMS / PKCS#7.
- X.509 certificate validation.
- PSrE interoperability.
- Healthcare document mapping.
- Standards compatibility.

Must not claim regulatory compliance without evidence.

## AGENT 10 - Independent Code Reviewer

Responsibilities:
- Review code independently.
- Identify defects.
- Review architecture consistency.
- Review authorization.
- Review tenant isolation.
- Detect regressions.
- Review maintainability.
- Validate test quality.
- Identify security risks.

This agent must not simply repeat the implementation agent's explanation.

Review findings must be classified:

- CRITICAL
- HIGH
- MEDIUM
- LOW
- INFORMATIONAL

---

# 4. AGENT CONFIGURATION

Create project-scoped custom Codex agent definitions.

Preferred location:

`.codex/agents/`

Create one TOML file per specialist.

Each agent definition must contain the supported fields:
- name
- description
- developer_instructions

Only use supported configuration fields.

Agent instructions must clearly define:
- Role.
- Responsibilities.
- Scope.
- Non-goals.
- Expected inputs.
- Expected outputs.
- Required tools or capabilities.
- Quality standards.
- Handoff requirements.

Do not give every agent unrestricted write access to every project area.

Use explicit ownership boundaries.

The Engineering Orchestrator remains the primary coordinator.

Avoid recursive delegation unless there is a clear reason.

---

# 5. REPOSITORY ENGINEERING GOVERNANCE

Create or update the root `AGENTS.md`.

Keep it concise.

It must define:

- Product context.
- Repository conventions.
- Architecture principles.
- Agent orchestration rules.
- Required skills.
- Testing requirements.
- Security rules.
- Documentation requirements.
- Human approval boundaries.

Do not put the entire system design into AGENTS.md.

Keep detailed procedures inside skills and references.

---

# 6. SKILL SYSTEM

Create reusable repository-scoped skills under:

`.agents/skills/`

Create the following initial skills.

### skill: medproof-orchestrator

Purpose:
Route tasks, identify dependencies, delegate work, and enforce SDLC.

### skill: product-discovery

Purpose:
Analyze requirements, create user stories, and define acceptance criteria.

### skill: architecture-design

Purpose:
Create or update SDD, ERD, API contracts, and ADRs.

### skill: rust-implementation

Purpose:
Implement Rust backend changes following repository conventions and TDD.

### skill: frontend-implementation

Purpose:
Implement Next.js interfaces and frontend integration.

### skill: blockchain-engineering

Purpose:
Implement and verify Solana anchoring and Merkle proofs.

### skill: security-review

Purpose:
Perform threat modeling, privacy analysis, and security checks.

### skill: code-change-verification

Purpose:
Run formatting, linting, tests, build checks, and integration validation.

### skill: independent-code-review

Purpose:
Review implementation independently before PR approval.

### skill: release-readiness

Purpose:
Prepare release checks, changelog, migration validation, and deployment readiness.

Each skill must contain:
- SKILL.md.
- Clear trigger description.
- Input requirements.
- Execution workflow.
- Expected output.
- Validation checklist.
- Failure handling.
- Human approval rules where relevant.

Create scripts or references only when they materially improve repeatability.

Do not create a large collection of redundant skills.

Use the installed skill creator if available, or follow the supported Codex skill format.

---

# 7. SDLC WORKFLOW

Implement the following standard workflow.

## Stage 1 - Request Intake

Trigger:
New feature request, bug report, technical debt, or engineering task.

Orchestrator:
1. Classify the request.
2. Identify affected domains.
3. Inspect repository context.
4. Read applicable documentation.
5. Identify missing information.
6. Assign priority and risk.
7. Create a task proposal.

Output:
Task specification.

## Stage 2 - Product Analysis

Product Manager:
1. Understand user problem.
2. Define expected behavior.
3. Identify affected user roles.
4. Define acceptance criteria.
5. Identify non-goals.
6. Identify dependencies.

Output:
User stories and acceptance criteria.

## Stage 3 - Architecture Review

Solution Architect:
1. Inspect current architecture.
2. Identify impacted modules.
3. Review data model.
4. Review API compatibility.
5. Identify security implications.
6. Propose technical approach.
7. Create ADR if needed.

Output:
Technical design.

## Stage 4 - Task Planning

Orchestrator:
1. Break down work into small tasks.
2. Assign specialist ownership.
3. Identify dependencies.
4. Identify tasks safe for parallel execution.
5. Define test strategy.
6. Define completion criteria.

Output:
Implementation plan.

## Stage 5 - Human Approval

Wait for human approval when:
- Scope materially changes.
- A new architectural dependency is introduced.
- A database migration is destructive or high-risk.
- Security architecture changes.
- External provider credentials are required.
- Infrastructure changes affect shared environments.
- Production deployment is requested.

Low-risk local work may proceed when explicitly authorized.

## Stage 6 - Implementation

Delegate independent tasks to specialist agents.

Rules:
- Use separate worktrees or isolated branches for parallel changes when supported.
- Assign one owner per conflicting file or module.
- Do not allow concurrent agents to edit the same migration or shared contract.
- Require implementation agents to report changed files.
- Require tests and verification evidence.
- Keep tasks small and reviewable.

## Stage 7 - Integration

Orchestrator:
1. Collect implementation outputs.
2. Resolve conflicting changes.
3. Review interface compatibility.
4. Validate database migrations.
5. Integrate modules.
6. Run full test suite.

## Stage 8 - Independent Review

Code Reviewer:
1. Inspect the actual diff.
2. Compare it against acceptance criteria.
3. Inspect security and authorization.
4. Inspect tenant isolation.
5. Inspect failure handling.
6. Inspect test quality.
7. Report findings.

Critical and high-severity findings must be resolved before proceeding.

## Stage 9 - QA

QA Engineer:
1. Run unit tests.
2. Run integration tests.
3. Run contract tests.
4. Run E2E tests where appropriate.
5. Run regression tests.
6. Validate acceptance criteria.

## Stage 10 - Pull Request

Generate:
- PR title.
- Summary.
- Technical changes.
- Database migration notes.
- API compatibility notes.
- Test evidence.
- Security implications.
- Deployment notes.
- Rollback considerations.

Never claim tests passed unless they were actually executed.

## Stage 11 - Release and Deployment

DevOps:
1. Validate release configuration.
2. Validate migrations.
3. Build artifacts.
4. Run deployment checks.
5. Deploy only to authorized environment.
6. Run smoke tests.
7. Monitor logs and metrics.

Production deployment always requires explicit human approval.

## Stage 12 - Post-Release

Orchestrator:
1. Summarize delivered work.
2. Update documentation.
3. Update backlog.
4. Record architecture decisions.
5. Record unresolved risks.
6. Capture lessons learned.

---

# 8. TASK LIFECYCLE

Use the following states:

BACKLOG
TRIAGED
ANALYSIS
DESIGN
READY
IN_PROGRESS
REVIEW
QA
BLOCKED
APPROVAL_REQUIRED
DONE

Every task must include:

- Task ID.
- Title.
- Description.
- Business value.
- Priority.
- Owner agent.
- Affected modules.
- Dependencies.
- Acceptance criteria.
- Test plan.
- Security impact.
- Status.
- Completion evidence.

A task must not be marked DONE unless all mandatory acceptance criteria are satisfied.

Do not create a fake task tracker or claim synchronization with an external issue tracker unless the corresponding integration is configured.

---

# 9. AUTOMATION AND QUALITY GATES

Create deterministic project automation.

Suggested scripts:

- `scripts/doctor.sh`
- `scripts/validate-docs.sh`
- `scripts/validate-architecture.sh`
- `scripts/verify-backend.sh`
- `scripts/verify-frontend.sh`
- `scripts/verify-security.sh`
- `scripts/verify-all.sh`

Inspect the repository before deciding actual commands.

Do not invent test commands.

Scripts must:
- Fail on errors.
- Return meaningful exit codes.
- Print useful output.
- Avoid exposing secrets.
- Work in the supported development environment.

Create CI workflows appropriate to the actual Git hosting provider.

For GitHub:
- Pull request checks.
- Rust formatting and linting.
- Rust tests.
- Frontend lint and tests.
- Build verification.
- Dependency and secret scanning.

For GitLab:
- Equivalent `.gitlab-ci.yml` pipeline stages.

Do not configure both platforms unless both are genuinely used.

## Required quality gates

GATE 1 - Requirement completeness.

GATE 2 - Architecture approval.

GATE 3 - Formatting and linting.

GATE 4 - Unit tests.

GATE 5 - Integration and contract tests.

GATE 6 - Security checks.

GATE 7 - Independent code review.

GATE 8 - Human approval.

GATE 9 - Deployment verification.

---

# 10. MEDPROOF-SPECIFIC SECURITY GUARDRAILS

The orchestration system must enforce these rules across all agents.

1. Never put patient PII or raw medical documents on Solana.
2. Never store private signing keys in plaintext.
3. Never expose tenant data across tenant boundaries.
4. Never treat a valid blockchain proof as proof of clinical truth.
5. Never treat an institutional cryptographic signature as automatically equivalent to a certified electronic signature.
6. Preserve historical signature verification after key rotation.
7. Make document versions immutable after issuance.
8. Use explicit authorization for patient document access.
9. Do not expose private patient information through public verification.
10. Do not claim BSrE or PSrE integration without a verified technical integration.
11. Do not claim legal or regulatory compliance without evidence.
12. Treat external provider responses and uploaded documents as untrusted input.

Security Engineer must review changes affecting:
- Cryptography.
- Authentication.
- Authorization.
- Tenant boundaries.
- Patient data.
- Signing keys.
- Public verification.
- Blockchain commitments.
- External signature providers.

---

# 11. PARALLEL EXECUTION POLICY

Parallel execution is encouraged only when tasks are independent.

Examples:

- Backend API and frontend UI can be developed in parallel after API contracts are approved.
- Blockchain proof implementation and signature adapter design can be parallelized when their interfaces are stable.
- Security review can inspect a completed implementation while QA prepares independent test scenarios.

Do not parallelize:
- Conflicting database migrations.
- Changes to the same core domain interface.
- Architecture decisions that have not been approved.
- Multiple agents modifying the same shared files.

The orchestrator must define:
- Agent assignment.
- Input artifacts.
- Expected output.
- File ownership.
- Dependencies.
- Integration plan.

---

# 12. PROJECT MANAGEMENT INTEGRATION

Design the workflow to support optional integrations.

Potential tools:
- GitHub or GitLab for source control.
- Linear or Jira for issue tracking.
- Slack for engineering notifications.
- CI/CD platform for deterministic validation.

Do not assume access or credentials.

If an integration is unavailable:
- Continue with repository-local workflow.
- Record the limitation.
- Do not fabricate external issue IDs or PR links.

---

# 13. REQUIRED DELIVERABLES

Create the following project operating system.

```text
AGENTS.md

.codex/
└── agents/
    ├── orchestrator.toml
    ├── product-manager.toml
    ├── solution-architect.toml
    ├── rust-backend.toml
    ├── frontend-engineer.toml
    ├── blockchain-engineer.toml
    ├── security-engineer.toml
    ├── qa-engineer.toml
    ├── devops-sre.toml
    ├── healthcare-interop.toml
    └── code-reviewer.toml

.agents/
└── skills/
    ├── medproof-orchestrator/
    │   └── SKILL.md
    ├── product-discovery/
    │   └── SKILL.md
    ├── architecture-design/
    │   └── SKILL.md
    ├── rust-implementation/
    │   └── SKILL.md
    ├── frontend-implementation/
    │   └── SKILL.md
    ├── blockchain-engineering/
    │   └── SKILL.md
    ├── security-review/
    │   └── SKILL.md
    ├── code-change-verification/
    │   └── SKILL.md
    ├── independent-code-review/
    │   └── SKILL.md
    └── release-readiness/
        └── SKILL.md

docs/
└── engineering/
    ├── AI-ENGINEERING-OPERATING-MODEL.md
    ├── AGENT-RESPONSIBILITIES.md
    ├── SDLC-WORKFLOW.md
    ├── QUALITY-GATES.md
    ├── TASK-LIFECYCLE.md
    ├── AUTOMATION-STRATEGY.md
    └── HUMAN-APPROVAL-POLICY.md

scripts/
├── doctor.sh
├── validate-docs.sh
├── validate-architecture.sh
├── verify-backend.sh
├── verify-frontend.sh
├── verify-security.sh
└── verify-all.sh

.github/ or .gitlab/
└── appropriate CI configuration
```

This is a proposed structure. Adapt it to existing repository conventions and avoid duplicating existing files.

---

# 14. EXECUTION STRATEGY

Work in two stages.

## STAGE A - DISCOVERY AND DESIGN

Do not modify files yet.

1. Inspect the repository.
2. Inspect existing documentation.
3. Inspect existing Codex configuration.
4. Inspect existing skills.
5. Inspect CI/CD configuration.
6. Identify the source control provider.
7. Identify existing test commands.
8. Identify missing product documentation.
9. Propose the final agent team.
10. Propose skills and workflows.
11. Identify security risks.
12. Present the proposed file changes.

Deliver a discovery report with:
- Current repository state.
- Existing configuration.
- Missing components.
- Proposed architecture.
- Agent responsibilities.
- Skill definitions.
- Workflow diagram.
- Quality gates.
- Approval boundaries.
- Implementation plan.

Wait for human approval before creating or modifying the orchestration system.

## STAGE B - IMPLEMENTATION

After approval:

1. Create the approved configuration files.
2. Create custom agents.
3. Create repository-scoped skills.
4. Create engineering documentation.
5. Create deterministic validation scripts.
6. Configure appropriate CI workflows.
7. Validate configuration formats.
8. Test scripts safely.
9. Verify agent discoverability.
10. Verify skill discoverability.
11. Check for duplicated or conflicting instructions.
12. Report all created and modified files.

Do not implement MedProof application features in this task.

---

# 15. FINAL ACCEPTANCE CRITERIA

The orchestration system is complete when:

- All approved specialist agents exist.
- Every agent has a clear job description.
- The orchestrator knows when to delegate.
- Skills are discoverable.
- SDLC workflow is documented.
- Task lifecycle is documented.
- Quality gates are documented.
- Human approval policy is explicit.
- Security rules are enforced in project guidance.
- Validation scripts run successfully.
- CI configuration matches the actual repository.
- No secrets are exposed.
- No application feature code was changed.
- All generated configuration and documentation are validated.

## FINAL REPORT

After completion, report:

1. Agent team created.
2. Skills created.
3. Workflow established.
4. CI/CD automation added.
5. Scripts created.
6. Validation results.
7. Remaining limitations.
8. Recommended next step.

Act as an engineering organization, not a code generator.

Optimize for correctness, maintainability, security, clear ownership, and predictable delivery rather than maximum code generation speed.

---

# 4\. Struktur repository yang saya rekomendasikan

Saya sedikit menyesuaikan struktur dari prompt agar tidak mencampur agent, skill, dan project documentation.

```text

medproof/
│
├── AGENTS.md
│
├── .codex/
│   └── agents/
│       ├── orchestrator.toml
│       ├── product-manager.toml
│       ├── solution-architect.toml
│       ├── rust-backend.toml
│       ├── frontend-engineer.toml
│       ├── blockchain-engineer.toml
│       ├── security-engineer.toml
│       ├── qa-engineer.toml
│       ├── devops-sre.toml
│       ├── healthcare-interop.toml
│       └── code-reviewer.toml
│
├── .agents/
│   └── skills/
│       ├── medproof-orchestrator/
│       ├── product-discovery/
│       ├── architecture-design/
│       ├── rust-implementation/
│       ├── frontend-implementation/
│       ├── blockchain-engineering/
│       ├── security-review/
│       ├── code-change-verification/
│       ├── independent-code-review/
│       └── release-readiness/
│
├── docs/
│   ├── product/
│   │   └── PRD.md
│   ├── architecture/
│   │   ├── SDD.md
│   │   ├── ERD.md
│   │   └── API-CONTRACT.md
│   ├── planning/
│   │   └── IMPLEMENTATION-BACKLOG.md
│   └── engineering/
│       ├── AI-ENGINEERING-OPERATING-MODEL.md
│       ├── SDLC-WORKFLOW.md
│       ├── QUALITY-GATES.md
│       └── HUMAN-APPROVAL-POLICY.md
│
├── scripts/
│   ├── doctor.sh
│   ├── verify-backend.sh
│   ├── verify-frontend.sh
│   └── verify-all.sh
│
└── .github/ or .gitlab/
    └── CI configuration
```

Codex mendukung custom agents melalui konfigurasi TOML, repository guidance melalui `AGENTS.md`, dan skill repository melalui `.agents/skills/`\. Subagents dapat mengerjakan pekerjaan independen secara paralel, sedangkan orchestrator mengumpulkan hasilnya. \[[Subagents](https://learn.chatgpt.com/docs/agent-configuration/subagents?utm_source=chatgpt.com); [Customization](https://learn.chatgpt.com/docs/customization/overview?translationFallback=de-DE&utm_source=chatgpt.com); [Using skills to accelerate OSS maintenance](https://developers.openai.com/blog/skills-agents-sdk?trk=article-ssr-frontend-pulse_little-text-block&utm_source=chatgpt.com)\]

# 5\. Plugin dan skill yang saya rekomendasikan

Saya sudah menemukan beberapa pilihan yang relevan untuk engineering workflow.

[![Microsoft to acquire GitHub - AfterDawn](https://images.openai.com/static-rsc-4/MQxBAceGnrUEa4aVYtruFN9023LDri6zwP0riUdkhozgQlDZr5pSjhV80Bw7bGSRJbX3q8HIL-_DEnJVkQp0R8Uc_BE_R-LJUvdgSIVU0wUUviW6N-SykoKlMvY_cSkwsPRwaeCKImnN-Rn-5r80G6ZcC9MFlmuAI2dkxWTMrpjpoOccSANo_rLDTpqgRwGH?purpose=fullsize)](https://www.afterdawn.com/news/article.cfm/2018/06/04/microsoft-to-acquire-github)

**GitHub**

(Recommended if using GitHub)

Repository, issues, pull requests, CI debugging, code changes.

[GitHub](https://github.com/?utm_source=chatgpt.com)

---

[![Linear: 21 Tools Exposed \[4M Visits/Mo\] | TechList.ai](https://images.openai.com/static-rsc-4/htML3ECJMutuv4rC9NtlH2bHDMSPeAMDHXlS3Kua8dETg4WcbAgnHe7I3tUMx9HCh5pB6h8cnnpabeC5JUK86r5wCVTOkHQ4UL1eA7kivLvIi3BcET8ePWG08OydouRbwjgSwk1gHxZSJVJvF3xJHnLQFuJL8_k-S_qjpE0NYvE8cbiZXZM-NrE_SSp8PxYp?purpose=fullsize)](https://techlist.ai/linear.app)

**Linear**

(Recommended)

Project backlog, cycles, issue tracking, initiatives, engineering planning.

[Linear](https://linear.app/?utm_source=chatgpt.com)

---

[![Zenning AI — AI for the work you never thought to automate](https://images.openai.com/static-rsc-4/fhN3K6BnwO2yAcNGzkqVAhVXKNLQ47EZQoq1RoMKytgjPdrmOtYjJpIfuS_BjRjGEqX4iySfR756EP3EErXInfPHjk6UBebE0k3vuubvrxqkp__w7OtSnUeoJ24LDAp5-m2WzDr-U4EvRjUIUweAIvLcUyoFST9pHcOQZ0mw_bf1kSTOapSuF_bbQC32sWCX?purpose=fullsize)](https://www.zenning.ai/)

**Slack**

(Optional)

Engineering notifications, PR updates, release reports, blockers.

[Slack](https://slack.com/?utm_source=chatgpt.com)

---

[![superpowers by obra - SourcePulse](https://images.openai.com/static-rsc-4/hGdinScWT3J_MLSPox34P3c-LNmWLKQQacgTC3HTxVpDLYUxDU07n7vPPZ_oG-h402gCYJz6_17-S1CCSwVKkXV44UYfPAgyF858MdnYjG26Z8Rqz7urdWl6YOWB-T-XDXecFn9wbbRuu3qsGaxoKydOm58D66Roxzhx8pH1EHByo9bTMShKlA13jFBhYOSG?purpose=fullsize)](https://www.sourcepulse.org/projects/16646160)

**Superpowers**

(Recommended)

Agentic development methodology: planning, TDD, debugging, collaboration.

[Superpowers repository](https://github.com/obra/superpowers?utm_source=chatgpt.com)

Plugin GitHub hanya diperlukan jika repository berada di GitHub. Jika MedProof menggunakan GitLab, gunakan GitLab sebagai source of truth dan manfaatkan GitLab CI/CD yang sudah tersedia. Untuk issue tracking, pilih Linear atau Jira, bukan keduanya sekaligus.

Plugin di atas sudah saya sarankan agar bisa Anda hubungkan. Penyambungan tetap memerlukan tindakan Anda.

## 6\. Skill yang sebaiknya dibuat sendiri untuk MedProof

Selain plugin umum, saya menyarankan membangun skill domain-specific.

| Skill | Manfaat |
|--------|--------|
| `$medproof-orchestrator` | Mengatur seluruh SDLC |
| `$rust-backend` | Standar implementasi Rust |
| `$solana-proof` | Commitment, Merkle, Solana |
| `$healthcare-interop` | FHIR, PAdES, PSrE |
| `$medical-document-security` | Privacy dan security review |
| `$medproof-qa` | Testing dan verification |
| `$release-readiness` | Release dan deployment |

Gunakan `$skill-creator` di Codex untuk membangun skill yang reusable. Skill berisi workflow dan instruksi; MCP/plugin menyediakan koneksi ke sistem eksternal. Keduanya memiliki fungsi berbeda. \[[Build skills – Plugins](https://developers.openai.com/plugins/build/skills?site_locale=en&utm_source=chatgpt.com); [Build skills](https://learn.chatgpt.com/docs/build-skills?kbid=111697&utm_source=chatgpt.com); [Skills – Plugins](https://developers.openai.com/plugins/concepts/skills?utm_source=chatgpt.com)\]

Dokumentasi\:

- Codex Subagents
- Build Skills
- Iterating Development Workflows with Codex
- Using Skills to Accelerate OSS Maintenance

---

# 7\. Automation tambahan yang layak dipasang

Saya tidak menyarankan semua aktivitas dijalankan oleh AI. Pisahkan pekerjaan deterministik dan pekerjaan yang memerlukan penilaian.

**Deterministic automation**

(CI/CD)

- Formatting dan lint.
- Unit dan integration tests.
- Dependency scanning.
- Secret scanning.
- Docker build.
- Migration validation.
- E2E testing.
- Deployment health check.
  
  ---
  
  **AI-assisted automation**
  
  (Codex agents)
- Requirement analysis.
- Architecture proposal.
- Issue breakdown.
- Code implementation.
- Code review.
- Test case generation.
- Bug investigation.
- Documentation synchronization.
- Release notes.
  
  ---
  
  **Human-controlled operations**
  
  (Approval required)
- Architecture changes.
- Destructive migration.
- Production secrets.
- Production database operations.
- Merge to protected branch.
- Production deployment.

Anda juga bisa menggunakan scheduled tasks di Codex untuk pekerjaan berulang seperti weekly engineering review, mengecek backlog yang tertunda, atau memeriksa PR yang belum selesai. Scheduled tasks dapat menggunakan skills dan plugin yang terhubung, tetapi bukan pengganti CI/CD. \[[Scheduled tasks](https://learn.chatgpt.com/docs/automations?utm_source=chatgpt.com); [Scheduled tasks](https://learn.chatgpt.com/docs/automations?translationFallback=pt-BR&utm_source=chatgpt.com)\]

## 8\. Urutan implementasi yang saya sarankan

Jangan langsung membuat 10 agent, 10 skill, dan puluhan automation dalam satu langkah. Buat fondasinya dulu.

1. **Step 1 - Engineering Orchestrator**
   
   Bangun `AGENTS.md`, orchestrator, dan 4 agent inti: Architect, Rust Backend, QA, Security.
2. **Step 2 - SDLC and Skills**
   
   Tambahkan Product Manager, Frontend, Blockchain, DevOps, Healthcare Interop, Reviewer, dan skill masing-masing.
3. **Step 3 - Quality Automation**
   
   Integrasikan validation scripts, testing, CI/CD, dan review gates.
4. **Step 4 - Project Management**
   
   Hubungkan GitHub/GitLab, Linear/Jira, dan Slack sesuai kebutuhan.
5. **Step 5 - Pilot**
   
   Jalankan satu fitur end-to-end: Document Issuance → Signature → Solana Anchor → Verification.

**Rekomendasi akhir saya\:** gunakan Codex native subagents sebagai tim eksekusi, `AGENTS.md` sebagai peraturan perusahaan, skills sebagai SOP setiap posisi, CI/CD sebagai quality control otomatis, dan Linear/GitHub atau GitLab sebagai project tracking. Jangan membangun custom agent orchestration server dulu.

Dengan desain tersebut, MedProof memiliki semacam *AI Software Engineering Department* yang dapat berkembang bersama produk, tetapi keputusan penting tetap berada di bawah kendali Anda.



---
Powered by [ChatGPT Exporter](https://www.chatgptexporter.com)