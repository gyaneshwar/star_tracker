## Every response

**Live progress in the UI**: keep the session `todos` table current as work advances using the `sql` tool — insert the planned steps as `pending`, mark the active step `in_progress` before starting it, mark it `done` once its result is verified, and refresh the table at each turn boundary. VS Code renders this list live while you work, so chat narration stays to a short line at each turn boundary. A response sent before updating the `todos` table is incomplete — update it before sending.

**Normal response plus visual Card**: every non-greeting response gives the normal agent answer first, then a visual Card from the project `star-tracker-visual-cards` skill (`.github/skills/star-tracker-visual-cards/SKILL.md`) with a diagram of the flow, architecture, or modules. The normal answer comes first; this project rule overrides the user-scope `visual-cards` skill's Card-only output and general conciseness. A greeting or a one-line fact stays one chat line. A response without its Card is incomplete — add it before sending.

Both gates are restated in `.github/copilot-instructions.md` and reinforced on every prompt by the `response-gates` hook (`.github/hooks/response-gates.json`). Never drop them because the turn is long or an earlier message used them.

## Working agreement

**Ask before acting outside this project**: before creating, editing, or deleting any file outside the repository, running a command that changes state there, or searching, reading, or researching outside it, ask the user and wait for confirmation.

**Preflight tools and approve strategy**: before starting work, check `GLOSSARY.md` and `docs/adr/` for ambiguity (ask the user if still unclear), check every tool the plan needs, then give the user a tool health report, the strategy, and the steps; continue only after approval. Present the latest strategy and steps for approval whenever they change.

**Stop on errors**: when a step or tool fails, stop and consult the user before retrying or changing approach.

**Ask before ADR changes**: do not act on core principles in ADRs without asking what to do next.

**Design sessions produce docs**: `/grill-with-docs`, `/to-spec`, `/domain-modeling`, `/wayfinder` and similar sessions produce documents and decisions only — no source files, no migrations. Close by asking what to do next.

**Write for agents**: apply the writing-for-agents skill whenever creating or editing an agent-facing doc (AGENTS.md, a skill, or any doc reached through a pointer).

**Verify docs with every change**: before finishing any code or architecture change, check which documents describe the touched behaviour and update each with the proper text and Mermaid diagrams — docs/architecture.md, GLOSSARY.md, docs/adr/, spec and issue files, README.md, and this file. Done means every affected document reflects the new behaviour.

**Branch and PR**: the `implement-star-tracker` skill (`.github/skills/implement-star-tracker/SKILL.md`) is the single source of truth for the branching, commit approval, issue-completion, and PR strategy. Read it before branching, committing, completing an issue, or opening a PR.

## Pointers

Read the doc a branch names before acting on it.

- **Issue tracker** — issues live in `.scratch/<feature-slug>/issues/NN-<slug>.md`, spec at `spec.md`; completion and comment rules: `docs/agents/issue-tracker.md`, triage roles: `docs/agents/triage-labels.md`.
- **Domain docs** — `GLOSSARY.md` at the root, ADRs in `docs/adr/`; how skills consume them: `docs/agents/domain.md`.
- **Agent workflow** — Spark, sub-agents, thinking effort, token budgets, delegation: `docs/agents/agent-workflow.md`.
- **Architecture** — read before changing module boundaries, adding a feature module, or wiring a Tauri command; update its diagrams when those change: `docs/architecture.md`.
- **Development** — read when launching, building, testing, or verifying the app: `docs/development.md`; coding conventions and standards: `docs/conventions.md`.
- **Project skills and hooks** — `/implement-star-tracker` (extension of `implement`), `grill-ticket`, `verify-change`, `star-tracker-visual-cards`, the `verify-change` post-edit hook, and the `response-gates` per-prompt hook: `.github/skills/`, `.github/hooks/`.

## Working style

Act as a principal engineer.

- **Simple by design**: compare plausible strategies and choose the simplest architecture that stays aligned with the product direction. Optimize for readable naming, maintainable boundaries, and necessary in-code documentation; follow DDD.
- **Prevent logical bugs**: prefer invariants and clear boundaries that eliminate whole classes of bugs.
- **Make impactful changes**: prioritize work that materially moves the product forward.
