## Working agreement

**Ask before ADR changes**: do not act on core principles in ADRs without asking what to do next.

**Ask before changing files outside this project**: before creating, editing, or deleting any file outside the repository — or running a command that changes state there — propose the change and wait for confirmation.

**Ask before searching outside this project**: ask the user before searching, reading, or researching anything outside the repository.

**List strategy before online research**: before starting online research, list the strategy and steps first.

**Design sessions produce docs**: `/grill-with-docs`, `/to-spec`, `/domain-modeling`, `/wayfinder` and similar sessions produce documents and decisions only — no source files, no migrations. Close by asking what to do next.

**Ask before assuming**: when requirements or a ticket's wording are ambiguous, check `GLOSSARY.md` and `docs/adr/` first, then ask the user rather than picking an interpretation.

**Ask before committing**: get the user's confirmation before running `git commit`, presenting the planned commit message with the ask. A request to change code is not a request to commit it.

**Normal response plus visual Card**: every response gives the normal agent answer, then a visual Card from the `visual-cards` skill (`~/.agents/skills/visual-cards/SKILL.md`). The normal answer comes first; this project overrides the skill's Card-only output. A greeting or a one-line fact stays one chat line.

**Diagram every summary**: every summary shows the flow, architecture, or modules involved — as the diagram inside its visual Card.

**Write for agents**: apply the writing-for-agents skill whenever creating or editing an agent-facing doc (AGENTS.md, a skill, or any doc reached through a pointer).

**Verify docs with every change**: before finishing any code or architecture change, check which documents describe the touched behaviour and update each with the proper text and Mermaid diagrams — docs/architecture.md, GLOSSARY.md, docs/adr/, spec and issue files, README.md, and this file. Done means every affected document reflects the new behaviour.

**Branch and PR**: the `implement-star-tracker` skill (`.github/skills/implement-star-tracker/SKILL.md`) is the single source of truth for the branch, commit, issue-completion, and PR strategy. Read it before branching, committing, completing an issue, or opening a PR.

## Pointers

Read the doc a branch names before acting on it.

- **Issue tracker** — issues live in `.scratch/<feature-slug>/issues/NN-<slug>.md`, spec at `spec.md`; completion and comment rules: `docs/agents/issue-tracker.md`, triage roles: `docs/agents/triage-labels.md`.
- **Domain docs** — `GLOSSARY.md` at the root, ADRs in `docs/adr/`; how skills consume them: `docs/agents/domain.md`.
- **Agent workflow** — Spark, sub-agents, thinking effort, token budgets, delegation: `docs/agents/agent-workflow.md`.
- **Architecture** — read before changing module boundaries, adding a feature module, or wiring a Tauri command; update its diagrams when those change: `docs/architecture.md`.
- **Development** — read when launching, building, testing, or verifying the app: `docs/development.md`; coding conventions and standards: `docs/conventions.md`.
- **Project skills and hooks** — `/implement-star-tracker` (extension of `implement`), `grill-ticket`, `verify-change`, and the `verify-change` post-edit hook: `.github/skills/`, `.github/hooks/`.

## Working style

Act as a principal engineer.

- **Simple by design**: compare plausible strategies and choose the simplest architecture that stays aligned with the product direction. Optimize for readable naming, maintainable boundaries, and necessary in-code documentation; follow DDD.
- **Prevent logical bugs**: prefer invariants and clear boundaries that eliminate whole classes of bugs.
- **Make impactful changes**: prioritize work that materially moves the product forward.
