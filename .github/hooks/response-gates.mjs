// Per-prompt response gate for Star Tracker: restate the two always-on response rules.
import { readFileSync } from "node:fs";

try {
  readFileSync(0, "utf8");
} catch {
  // No payload on stdin; still emit the reminder.
}

const lines = [
  "Star Tracker response gates (AGENTS.md; apply to every response):",
  "1. Live progress: keep the session `todos` table current with the `sql` tool — planned steps `pending`, active step `in_progress` before starting, `done` once verified. Update it before sending any response.",
  "2. Response shape: normal answer first, then an inline `html-preview` Card from the project `star-tracker-visual-cards` skill (.github/skills/star-tracker-visual-cards/SKILL.md) with an SVG diagram; greetings and one-line facts stay one line.",
  "A response missing either gate is incomplete — update the todos and add the Card before sending.",
];

process.stdout.write(JSON.stringify({ additionalContext: lines.join("\n") }));
