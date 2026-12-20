# Design System: MedProof

## 1. Visual Theme & Atmosphere

Operate mode: a quiet workspace for institution staff and document verifiers. Use balanced density, a stable navigation rail and an asymmetric content area with a clear primary task. Keep evidence and status legible under time pressure. The design is a handoff for future implementation; each action must be connected to an available API.

## 2. Color Palette & Roles

- **Canvas** (`#FAFAFA`) — application background.
- **Surface** (`#FFFFFF`) — forms and content surfaces.
- **Ink** (`#18181B`) — primary text.
- **Secondary** (`#52525B`) — supporting text.
- **Border** (`#D4D4D8`) — separators and input boundaries.
- **Trust teal** (`#0F766E`) — the single accent for primary actions, selection and focus rings.

Use text and icons as well as color for status. Verify WCAG AA contrast in the rendered states.

## 3. Typography Rules

Use Geist for headings and body, Geist Mono for identifiers and timestamps. Body text starts at 1rem with 1.5 line height; section headings use 1.25rem and medium weight. Keep prose within 65ch. Avoid serif typography in application screens.

## 4. Component Stylings

Use real shadcn/ui Button, Input, Label, Card, Alert, Badge and Separator components. Place labels above fields and errors below them. Use a visible focus ring and explicit button labels. Reserve cards for distinct tasks; use separators for evidence rows. Loading states preserve layout dimensions. Empty and error states explain the next available action.

## 5. Layout Principles

At desktop widths, use a narrow navigation area and a flexible content column capped at 1400px. Below 768px, collapse to one column with a labelled navigation control. Keep interactive targets at least 44px and prevent horizontal page overflow. Keep long identifiers wrappable.

## 6. Motion & Interaction

Use 150–200ms transitions for focus and state changes, limited to opacity and transform. Respect reduced-motion preferences. Avoid continuous motion in clinical workflows. Preserve focus across errors and return focus after dialogs close.

## 7. Anti-Patterns

No neon glows, pure black, decorative gradients, equal three-card rows, generic placeholder identities, or status conveyed by color alone. Never show a verification result as valid when its check has not run (PRD §13.4).

## Authentication handoff · TASK-106

PRD §§4.2, 6 and backlog §4 Phase 1 define the users and scope. The entry screen presents “Sign in to MedProof” and one action to continue to the identity provider. Keycloak owns credential entry. Show a retryable service error if sign-in cannot start; never display tokens or provider diagnostics. After authentication, load the current account from `GET /api/v1/auth/me`; show a generic access denial for an unlinked or inactive account. Do not infer tenant access from the account response.

Use Button for the entry action and Alert for failures. Credential inputs belong to Keycloak. Keep a layout-stable loading state during the account request, disable duplicate submissions, announce asynchronous errors and move focus to the error summary when action is required. Restore focus after returning from the identity provider.

| Account response | Interface behavior |
| --- | --- |
| 200 | Show the stored account identity, including a neutral label when email is null. Open a tenant destination only after membership and permissions are verified. |
| 401 | Follow the frozen session contract for at most one refresh attempt; otherwise return to sign-in. |
| 403 | Show a generic access denial and offer sign-out or the institution's support channel. |
| 503 | Show a retry action and a generic service message. Do not expose provider diagnostics. |

Login, refresh and logout depend on TASK-103/104 and the agreed session contract; keep the interface unshipped until those flows work. Tenant navigation depends on TASK-110/111. Verify desktop and single-column mobile layouts, keyboard focus, success, denial and service failure against the real API.
