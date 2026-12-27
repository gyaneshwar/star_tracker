---
name: grill-ticket
description: "Grill a Star Tracker issue ticket before implementation: read it against GLOSSARY.md, docs/adr/, docs/architecture.md and the SQLite schema, ask the user the frontier of clarifying questions, and record the answers in the issue file. Use before implementing a ticket or when a ticket's wording is ambiguous."
---

# grill-ticket

Before implementing a ticket, find what its wording leaves unspecified and settle it with the user. Use this on `.scratch/star-tracker/issues/NN-*.md` files.

## Process

1. **Read the ticket against its contract.** Read the issue file, `.scratch/star-tracker/spec.md`, `GLOSSARY.md`, the relevant `docs/adr/` files, `docs/architecture.md` (schema and modules), and `src-tauri/migrations/`. Look up every fact you can from these files yourself — never ask the user for something you can look up.
2. **Grill the frontier.** Call the Skill tool with `grilling` on the ticket. The frontier is every decision the ticket leaves open that its prerequisites do not block: wording that clashes with `GLOSSARY.md`, fields the schema does not carry, state transitions between features (for example Log off / login), and checkboxes whose meaning is ambiguous. Ask the whole frontier in one round, numbered, each with a recommended answer. Wait for the answers before the next round.
3. **Record the decisions.** Append the settled answers under `## Comments` in the issue file. If an answer changes a domain term or a decision, apply the `domain-modeling` skill and confirm with the user before editing `GLOSSARY.md` or `docs/adr/` (AGENTS.md: ask before ADR or state changes).

**Done when:** the frontier is empty, the user confirms the shared understanding, and the issue file records the answers. Do not act on the ticket before that.
