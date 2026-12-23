## Working agreement

**Do not take actions w.r.t core principals in ADRs without asking me what to do next.** Before creating , deleting and editing files or running commands that change state out of the project file, propose the next action and wait for my confirmation.

**Ask before committing**: get the user's confirmation before running `git commit`, presenting the planned commit message with the ask. A request to change code is not a request to commit it.

**Diagram every summary**: close each summary to the user with a Mermaid diagram showing the flow, architecture, or modules involved.

**Write for agents**: apply the writing-for-agents skill whenever creating or editing an agent-facing doc (AGENTS.md, a skill, or any doc reached through a pointer).

**Branch and PR**: make every change on a branch, never directly on `main`; open a pull request into `main` for each change and do not commit without user approval, make sure the respective issue (see `docs/agents/issue-tracker.md`)  is also updated with appropriate status in the same changes. State the reasons for the change in the PR and include a Mermaid diagram of the affected flow, architecture, or modules to make the review easy to navigate.

## Agent skills



### Issue tracker

Issues live as markdown files under `.scratch/<feature-slug>/` in this repo (local markdown). See `docs/agents/issue-tracker.md`.

### Triage labels

The five canonical triage roles map 1:1 to label strings (`needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`). See `docs/agents/triage-labels.md`.

### Domain docs

Single-context: `GLOSSARY.md` at the root, ADRs under `docs/adr/`. See `docs/agents/domain.md`.

### Agent workflow

Main agent Spark (`spark`, model `deepseek-v4-pro`) owns critical decisions and final results; `deepseek-flash` sub-agents handle only self-contained operations they can finish properly. Read when delegating, budgeting tokens (1M per task), or estimating completion. See `docs/agents/agent-workflow.md`.

## Architecture

Layers, feature modules, and the request path: see `docs/architecture.md`. Read it before changing module boundaries, adding a feature module, or wiring a new Tauri command; update it when those change.

## Coding standards

Read Rust and TypeScript standards before writing or reviewing code. Only read respective files as needed and reduce the token usage.

- Rust: `docs/standards/google-rust-style-guide.md`, `docs/standards/microsoft-rust-guidelines.md`
- TypeScript: `docs/standards/google-typescript-style-guide.md`, `docs/standards/microsoft-typescript-guidelines.md`

## Working style

Act as a principal engineer.

- **Simple by design**: compare plausible strategies and choose the simplest architecture that stays aligned with the product direction. Optimize for readable naming, maintainable boundaries, and necessary in-code documentation; follow DDD.
- **Prevent logical bugs**: prefer invariants and clear boundaries that eliminate whole classes of bugs.
- **Ask before assuming**: when requirements or methods are ambiguous, ask the user for clarity and confirm the approach.
- **Make impactful changes**: prioritize work that materially moves the product forward.
