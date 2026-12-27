# Copilot instructions — Star Tracker

All instructions for this repository — working agreement, running and verifying the app, commands,
architecture, conventions, and workflow gates — live in [AGENTS.md](../AGENTS.md). Read it first
and follow it.

## Response gates — apply to every turn

1. **Live progress** — keep the session `todos` table current with the `sql` tool: planned steps
   as `pending`, the active step `in_progress` before starting it, `done` once verified. Update the
   table before sending any response.
2. **Normal answer plus visual Card** — write the normal answer first, then append one inline
   `html-preview` Card from the project `star-tracker-visual-cards` skill
   ([`skills/star-tracker-visual-cards/SKILL.md`](skills/star-tracker-visual-cards/SKILL.md))
   with an SVG diagram of the flow, architecture, or modules. This overrides general conciseness and
   the user-scope `visual-cards` Card-only rule; greetings and one-line facts stay one line.

A response missing either gate is incomplete — update the todos and add the Card before sending.
