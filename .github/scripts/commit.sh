#!/usr/bin/env bash
# Commit the current Star Tracker branch using a message file.
# Usage: commit.sh <message-file>
set -euo pipefail

usage() {
  cat <<'EOF'
Usage: commit.sh <message-file>

Commits the current branch using the message in <message-file>.
- Refuses main, master, and detached HEAD.
- Commits staged changes when present; otherwise stages all changes.
- Refuses staged secret or generated paths.
- Appends the Copilot co-author trailer when absent.
EOF
}

if [[ ${1:-} == "-h" || ${1:-} == "--help" ]]; then
  usage
  exit 0
fi
if [[ $# -ne 1 ]]; then
  usage >&2
  exit 2
fi

message_file="$1"
if [[ ! -f "$message_file" || ! -r "$message_file" ]]; then
  echo "commit.sh: message file is not readable: $message_file" >&2
  exit 1
fi
if ! grep -q '[^[:space:]]' "$message_file"; then
  echo "commit.sh: message file is empty: $message_file" >&2
  exit 1
fi

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
repo_root="$(cd "$script_dir/../.." && pwd)"

git_repo() { git -C "$repo_root" "$@"; }

if ! git_repo rev-parse --git-dir >/dev/null 2>&1; then
  echo "commit.sh: $repo_root is not a git repository" >&2
  exit 1
fi

branch="$(git_repo symbolic-ref --quiet --short HEAD || true)"
if [[ -z "$branch" ]]; then
  echo "commit.sh: HEAD is detached; check out a feature branch first" >&2
  exit 1
fi
case "$branch" in
  main | master)
    echo "commit.sh: refusing to commit on $branch; create a <type>/<issue-slug> branch first" >&2
    exit 1
    ;;
esac

if git_repo diff --name-only --diff-filter=U | grep -q .; then
  echo "commit.sh: resolve unmerged paths before committing" >&2
  exit 1
fi

if git_repo diff --cached --quiet; then
  if ! git_repo status --porcelain | grep -q .; then
    echo "commit.sh: nothing to commit" >&2
    exit 1
  fi
  git_repo add -A
fi

if git_repo diff --cached --quiet; then
  echo "commit.sh: nothing staged to commit" >&2
  exit 1
fi

staged_files="$(git_repo diff --cached --name-only --diff-filter=ACMR)"
blocked="$(printf '%s\n' "$staged_files" |
  grep -Ev '(^|/)\.env\.(example|sample)$' |
  grep -E '(^|/)(\.env(\..+)?|id_rsa(\..+)?|.*\.(pem|key|p12|log))$|^(node_modules|dist|src-tauri/target|src-tauri/gen)/' || true)"
if [[ -n "$blocked" ]]; then
  echo "commit.sh: refusing to commit sensitive or generated files:" >&2
  while IFS= read -r file; do
    [[ -n "$file" ]] && printf '  %s\n' "$file" >&2
  done <<< "$blocked"
  exit 1
fi

tmp="$(mktemp "${TMPDIR:-/tmp}/star-tracker-commit.XXXXXX")"
cleanup() { rm -f "$tmp"; }
trap cleanup EXIT

awk '1' "$message_file" > "$tmp"
if ! grep -q '^Co-authored-by:' "$message_file"; then
  printf '\nCo-authored-by: Copilot <223556219+Copilot@users.noreply.github.com>\n' >> "$tmp"
fi

git_repo commit -F "$tmp"
printf 'Committed %s on %s\n' "$(git_repo rev-parse --short HEAD)" "$branch"

if [[ -n "$(git_repo status --porcelain)" ]]; then
  echo "Unstaged changes remain:"
  git_repo status --short
fi
