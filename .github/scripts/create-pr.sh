#!/usr/bin/env bash
# Push the current Star Tracker branch and open a pull request into main.
# Usage: create-pr.sh <title> <body-file>
set -euo pipefail

usage() {
  cat <<'EOF'
Usage: create-pr.sh <title> <body-file>

Pushes the current branch and opens a pull request into main.
- Refuses main, master, and detached HEAD.
- Requires a clean working tree.
- Requires the body file to contain "## Summary" and a fenced Mermaid diagram.
- Refuses when an open pull request already exists for the branch.
EOF
}

if [[ ${1:-} == "-h" || ${1:-} == "--help" ]]; then
  usage
  exit 0
fi
if [[ $# -ne 2 ]]; then
  usage >&2
  exit 2
fi

title="$1"
body_file="$2"

if [[ -z "${title//[[:space:]]/}" ]]; then
  echo "create-pr.sh: PR title is empty" >&2
  exit 1
fi
if [[ "$title" == *$'\n'* ]]; then
  echo "create-pr.sh: PR title must be a single line" >&2
  exit 1
fi
if [[ ! -f "$body_file" || ! -r "$body_file" ]]; then
  echo "create-pr.sh: body file is not readable: $body_file" >&2
  exit 1
fi
if ! grep -q '[^[:space:]]' "$body_file"; then
  echo "create-pr.sh: body file is empty: $body_file" >&2
  exit 1
fi
if ! grep -Eq '^##[[:space:]]+Summary[[:space:]]*$' "$body_file"; then
  echo "create-pr.sh: PR body must include a '## Summary' section" >&2
  exit 1
fi
if ! grep -Eq '^```mermaid[[:space:]]*$' "$body_file"; then
  echo "create-pr.sh: PR body must include a fenced Mermaid diagram" >&2
  exit 1
fi

body_dir="$(cd "$(dirname "$body_file")" && pwd)"
body_file="$body_dir/$(basename "$body_file")"

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
repo_root="$(cd "$script_dir/../.." && pwd)"

git_repo() { git -C "$repo_root" "$@"; }

if ! git_repo rev-parse --git-dir >/dev/null 2>&1; then
  echo "create-pr.sh: $repo_root is not a git repository" >&2
  exit 1
fi

branch="$(git_repo symbolic-ref --quiet --short HEAD || true)"
if [[ -z "$branch" ]]; then
  echo "create-pr.sh: HEAD is detached; check out a feature branch first" >&2
  exit 1
fi

base="${BASE_BRANCH:-main}"
case "$branch" in
  "$base" | main | master)
    echo "create-pr.sh: refusing to open a PR from $branch; use a feature branch" >&2
    exit 1
    ;;
esac

if [[ -n "$(git_repo status --porcelain)" ]]; then
  echo "create-pr.sh: working tree is not clean; commit or remove changes first" >&2
  git_repo status --short >&2
  exit 1
fi

if ! git_repo remote get-url origin >/dev/null 2>&1; then
  echo "create-pr.sh: git remote 'origin' is not configured" >&2
  exit 1
fi

if ! command -v gh >/dev/null 2>&1; then
  echo "create-pr.sh: GitHub CLI (gh) is required" >&2
  exit 1
fi
if ! gh auth status >/dev/null 2>&1; then
  echo "create-pr.sh: gh is not authenticated; run gh auth login" >&2
  exit 1
fi

existing_url="$(cd "$repo_root" && gh pr list --head "$branch" --state open --json url --jq '.[0].url // empty')" || {
  echo "create-pr.sh: could not query existing pull requests" >&2
  exit 1
}
if [[ -n "$existing_url" ]]; then
  echo "create-pr.sh: an open PR already exists for $branch: $existing_url" >&2
  exit 1
fi

git_repo push -u origin "$branch" >&2

pr_url="$(cd "$repo_root" && GH_PROMPT_DISABLED=1 gh pr create \
  --base "$base" \
  --head "$branch" \
  --title "$title" \
  --body-file "$body_file")" || {
  echo "create-pr.sh: gh pr create failed" >&2
  exit 1
}

printf '%s\n' "$pr_url"
