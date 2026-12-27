---
name: implement-star-tracker
description: "Star Tracker extension of /implement: grill the issue, implement the ticket, verify tests and build, sweep the docs, complete the issue, and open the PR into main."
disable-model-invocation: true
---

# implement-star-tracker

Star Tracker extension of the personal `implement` skill. It keeps `implement` unchanged and wraps it in the project gates from [AGENTS.md](../../../AGENTS.md): grill the ticket first, read the named context files, verify, sweep the docs, complete the issue, open the PR.

Use it as `/implement-star-tracker <issue path or #NN>`.

## 1. Resolve the ticket

Resolve the user's reference to a file under `.scratch/star-tracker/issues/`: a path, or `#NN` matching `NN-*.md`. State the issue title before starting. If the reference is ambiguous, ask.

Read the issue file and its `Status:` line, and `.scratch/star-tracker/spec.md`.

**Done when:** the issue file path and title are stated and its checkbox list is in view.

## 2. Read the named context files

Read these before writing code, and name any you cite by path:

- `AGENTS.md` — working agreement and pointers
- `docs/development.md` — run, build, test, and verify commands
- `docs/conventions.md` — domain conventions and coding standards
- `GLOSSARY.md` — domain vocabulary (use these terms; avoid the listed synonyms)
- `docs/architecture.md` — layers, feature modules, request path, schema diagram
- The ADRs in `docs/adr/` that touch the area
- `docs/standards/` — Rust or TypeScript guidelines for the files you will touch
- `src-tauri/migrations/` — the schema the change must fit

**Done when:** every file above that bears on the ticket has been read.

## 3. Grill the ticket

Call the Skill tool with `grill-ticket` on the issue file. Do not write code until the user confirms the shared understanding.

**Done when:** `grill-ticket` reports an empty frontier and the user says to proceed.

## 4. Branch and commit approval

Create branch `<type>/<issue-slug>` (for example `feature/countdown-core`) if on `main`; never work on `main`. The `implement` loop commits, so present the planned commit message and get the user's confirmation before it commits (AGENTS.md: ask before committing).

**Done when:** the branch is not `main` and the user has approved the commit.

## 5. Implement

Call the Skill tool with `implement` if it is available; otherwise run the same contract directly — use `tdd` at pre-agreed seams, run typechecking and single test files regularly and the full suite at the end, commit to the current branch, then call `code-review` and commit fixes on top.

**Done when:** every checkbox in the issue is satisfied in code and `implement` (or its contract) has finished with review fixes committed.

## 6. Verify and sweep the docs

Call the Skill tool with `verify-change`. It runs the project commands and sweeps every doc the change affects.

**Done when:** `verify-change` reports tests, typecheck, and build green and every affected document updated with text and Mermaid diagrams.

## 7. Complete the issue and open the PR

- Set the issue's `Status:` line to `completed` and tick every satisfied checkbox (see `docs/agents/issue-tracker.md`).
- Push the branch and open a PR into `main` — use `gh pr create` (or the `pr` skill). The body states why the change exists and includes a Mermaid diagram of the affected flow, architecture, or modules.

**Done when:** the issue file is updated and the PR into `main` exists.

## 8. Close

Summarise the work in the normal response and its visual Card from the `visual-cards` skill, with a diagram of the affected flow, architecture, or modules (AGENTS.md: normal response plus visual Card, diagram every summary). Done when the tests and build pass, every affected doc reflects the new behaviour, the issue is complete, and the PR is open.
