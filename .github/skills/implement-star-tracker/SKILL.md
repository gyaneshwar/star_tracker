---
name: implement-star-tracker
description: "Star Tracker extension of /implement and single source of truth for the branch and PR strategy: grill the issue, branch, implement, verify tests and build, sweep the docs, complete the issue, and create or update the PR into main through the commit and PR scripts."
disable-model-invocation: true
---

# implement-star-tracker

Star Tracker extension of the personal `implement` skill. It keeps `implement` unchanged and wraps it in the project gates from [AGENTS.md](../../../AGENTS.md): grill the ticket first, read the named context files, branch, verify, sweep the docs, complete the issue, open the PR.

This skill is the single source of truth for the branch, commit, issue-completion, and PR strategy. Every change — code, docs, or issue file — follows it. Commits go through `.github/scripts/commit.sh`; PRs go through `.github/scripts/create-pr.sh`.

Use it as `/implement-star-tracker <issue path or #NN>`.

Every turn follows the response gates in [AGENTS.md](../../../AGENTS.md): keep the session `todos` table current with the `sql` tool, and end with the normal answer first, then a visual Card from the project `star-tracker-visual-cards` skill (`.github/skills/star-tracker-visual-cards/SKILL.md`).

## 0. Plan in the session todos

Using the `sql` tool on the session `todos` table, insert the steps of this skill that apply (1–8, plus their sub-steps) as `pending` before starting work. Mark the active step `in_progress` before starting it, mark it `done` once its `Done when:` criterion is verified, and refresh the table at every turn boundary.

**Done when:** the session `todos` table lists the planned steps and the active step is `in_progress`.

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

- Branch naming: `<type>/<issue-slug>` (for example `feature/countdown-core`, `docs/copilot-instructions`). Never commit on `main`; when on `main`, create the branch from `main` first.
- Write the planned commit message to a temporary file outside the repository (`mktemp`). Keep the subject line at most 72 characters and add a body explaining why when the change is non-trivial.
- Present the planned message to the user and wait for explicit approval.
- Run `.github/scripts/commit.sh <message-file>`. It refuses `main`, `master`, detached HEAD, secrets, and generated paths, and appends the Copilot co-author trailer when absent.
- Delete the temporary message file.

**Done when:** the branch is not `main`, the user has approved the planned commit message, and `commit.sh` printed `Committed <hash> on <branch>`.

## 5. Implement

Call the Skill tool with `implement` if it is available; otherwise run the same contract directly — use `tdd` at pre-agreed seams, run typechecking and single test files regularly and the full suite at the end. Route every commit, including `code-review` fixes, through section 4 and `.github/scripts/commit.sh` instead of running `git commit` directly.

**Done when:** every checkbox in the issue is satisfied in code and `implement` (or its contract) has finished with review fixes committed through `commit.sh`.

## 6. Verify and sweep the docs

Call the Skill tool with `verify-change`. It runs the project commands and sweeps every doc the change affects.

**Done when:** `verify-change` reports tests, typecheck, and build green and every affected document updated with text and Mermaid diagrams.

## 7. Complete the issue and open the PR

- Update the issue file in the same PR: set its `Status:` line to `completed` and tick every satisfied checkbox (see `docs/agents/issue-tracker.md`).
- Commit the issue update through section 4 and `.github/scripts/commit.sh`; confirm the working tree is clean.
- Write the PR body to a temporary file outside the repository. State why the change exists and include a Mermaid diagram of the affected flow, architecture, or modules. Use the `pr` skill's template when available; the body must contain `## Summary` and a fenced `mermaid` block.
- Present the PR title and body to the user and get approval before pushing the branch and opening the PR.
- Run `.github/scripts/create-pr.sh "<title>" <body-file>`. It refuses `main` and dirty trees; when an open PR already exists for the branch, it updates the PR title and body. On every follow-up push, rerun it with the updated title and body.
- Delete the temporary body file.

**Done when:** the issue file is updated and committed, the working tree is clean, and `create-pr.sh` printed the PR URL into `main`.

## 8. Close

End every turn — not only Close — with the normal response first, then a visual Card from the project `star-tracker-visual-cards` skill ([`.github/skills/star-tracker-visual-cards/SKILL.md`](../star-tracker-visual-cards/SKILL.md)) with a diagram of the affected flow, architecture, or modules, and leave the session `todos` table current.

Done when the tests and build pass, every affected doc reflects the new behaviour, the issue is complete, the PR is open, the final response carries its visual Card, and every finished todo is `done`.
