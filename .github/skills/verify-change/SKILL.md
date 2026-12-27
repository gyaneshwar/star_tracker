---
name: verify-change
description: "Verify a Star Tracker code or architecture change: run cargo test, cargo clippy, npm run typecheck and npm run build, then sweep the docs (docs/architecture.md text and Mermaid diagrams, GLOSSARY.md, docs/adr/, spec and issue files, README.md, AGENTS.md, docs/development.md, docs/conventions.md) until every affected document reflects the new behaviour. Use after any code or architecture change, or when the verify-change hook reports a change."
---

# verify-change

Run the checks and the docs sweep that make a Star Tracker change done (AGENTS.md: verify docs with every change).

## 1. Run the checks

From the repository root:

```sh
cargo test --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets
npm run typecheck
npm run build
```

Fix failures before continuing. Clippy pedantic and restriction lints are `warn` in `src-tauri/Cargo.toml`; keep them clean, and every `#[allow(…)]` needs a `reason = "…"`.

## 2. Sweep the docs

Read each document below and update every one that describes behaviour the change touched — text and Mermaid diagrams:

- `docs/architecture.md` — layers, feature modules, request path, schema `erDiagram`, and module/sequence diagrams. Any change to the schema, module boundaries, or Tauri commands updates the diagrams here.
- `GLOSSARY.md` — new or changed domain terms, using the defined vocabulary.
- `docs/adr/` — add an ADR when an architectural decision changes (ask the user first).
- `.scratch/star-tracker/spec.md` and the touched issue file — ticks, `Status:`, and decisions.
- `README.md` — toolchain, run/build commands, log location.
- `AGENTS.md` — working agreement and pointers; `docs/development.md` — run/verify commands; `docs/conventions.md` — conventions and coding standards.
- `docs/agents/*.md` — when workflow, issue-tracker, or agent-workflow rules change.

## 3. Keep the response gates

Update the session `todos` table as each check and the doc sweep finish. End the final response with the normal answer first, then an inline `html-preview` Card from the project `star-tracker-visual-cards` skill ([`../star-tracker-visual-cards/SKILL.md`](../star-tracker-visual-cards/SKILL.md)) with a diagram.

**Done when:** the session `todos` table is current, all four commands pass, every document that describes the touched behaviour states the new behaviour with its Mermaid diagrams updated, and the response carries the visual Card. Reply with a one-line per-check result and the list of documents changed (or "no doc changes needed" with the reason).
