// Post-edit gate for Star Tracker: after a code file under src/ or src-tauri/ is
// edited, run the checks and remind the model to sweep the docs.
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import path from "node:path";

function readPayload() {
  try {
    return JSON.parse(readFileSync(0, "utf8"));
  } catch {
    return {};
  }
}

function editedPath(payload) {
  const args = payload.toolArgs ?? payload.tool_input ?? {};
  return args.path ?? args.file_path ?? args.filePath ?? null;
}

function isCodeFile(relativePath) {
  if (relativePath.endsWith(".md")) return false;
  if (relativePath.startsWith("src/")) return true;
  if (relativePath.startsWith("src-tauri/")) {
    return (
      relativePath.startsWith("src-tauri/src/") ||
      relativePath.startsWith("src-tauri/migrations/") ||
      relativePath.startsWith("src-tauri/tests/") ||
      relativePath === "src-tauri/Cargo.toml" ||
      relativePath === "src-tauri/build.rs"
    );
  }
  return ["index.html", "vite.config.ts", "tsconfig.json", "package.json"].includes(
    relativePath,
  );
}

function run(command, cwd) {
  const result = spawnSync("bash", ["-c", command], {
    cwd,
    encoding: "utf8",
    timeout: 120_000,
  });
  const output = `${result.stdout ?? ""}${result.stderr ?? ""}`.trim();
  return {
    ok: result.status === 0 && !result.error,
    status: result.status,
    tail: output.split("\n").slice(-25).join("\n"),
  };
}

const payload = readPayload();
const cwd = payload.cwd ?? process.env.COPILOT_PROJECT_DIR ?? process.cwd();
const projectDir = process.env.COPILOT_PROJECT_DIR ?? cwd;
const file = editedPath(payload);
if (!file) process.exit(0);

const absolute = path.resolve(cwd, file);
const relative = path.relative(projectDir, absolute).split(path.sep).join("/");
if (relative.startsWith("..") || !isCodeFile(relative)) process.exit(0);

const checks = [
  ["npm run typecheck", run("npm run typecheck", projectDir)],
  [
    "cargo test --manifest-path src-tauri/Cargo.toml",
    run("cargo test --manifest-path src-tauri/Cargo.toml", projectDir),
  ],
];

const failed = checks.filter(([, result]) => !result.ok);
const lines = [
  `Star Tracker verify-change hook: edited ${relative}.`,
  ...checks.map(([name, result]) => `${name}: ${result.ok ? "passed" : "FAILED"}`),
];
if (failed.length > 0) {
  lines.push(
    "",
    ...failed.flatMap(([name, result]) => [`--- ${name} ---`, result.tail]),
  );
}
lines.push(
  "",
  "After any code or architecture change, sweep the docs before calling the work done —",
  "update every one that describes the touched behaviour (text + Mermaid diagrams):",
  "docs/architecture.md (layers, modules, request path, schema erDiagram), GLOSSARY.md,",
  "docs/adr/, docs/development.md, docs/conventions.md, .scratch/star-tracker/spec.md and the",
  "issue file, README.md, AGENTS.md.",
  'Use the "verify-change" skill.',
  "",
  "Before your next response: refresh the session `todos` table and end with the normal answer plus the project `star-tracker-visual-cards` Card.",
);

process.stdout.write(JSON.stringify({ additionalContext: lines.join("\n") }));
