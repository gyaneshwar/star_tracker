#!/usr/bin/env bash
# Push the current Star Tracker branch and create or update a pull request into main.
# Usage: create-pr.sh <title> <body-file>
set -euo pipefail

usage() {
  cat <<'EOF'
Usage: create-pr.sh <title> <body-file>

Pushes the current branch and creates or updates a pull request into main.
- Refuses main, master, and detached HEAD.
- Requires a clean working tree.
- Requires the body file to contain "## Summary" and a fenced Mermaid diagram.
- Updates the open pull request's title and body when one already exists for the branch.
- Uses gh when installed and authenticated; otherwise uses the GitHub REST API with
  the token from git credential fill.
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

origin_url="$(git_repo remote get-url origin 2>/dev/null || true)"
if [[ -z "$origin_url" ]]; then
  echo "create-pr.sh: git remote 'origin' is not configured" >&2
  exit 1
fi

use_gh=false
if command -v gh >/dev/null 2>&1 && gh auth status >/dev/null 2>&1; then
  use_gh=true
fi

token=""
owner=""
repo=""
if [[ "$use_gh" == false ]]; then
  if ! command -v curl >/dev/null 2>&1; then
    echo "create-pr.sh: gh is not authenticated and curl is not installed; run gh auth login" >&2
    exit 1
  fi
  if ! command -v jq >/dev/null 2>&1; then
    echo "create-pr.sh: gh is not authenticated and jq is not installed; run gh auth login" >&2
    exit 1
  fi
  token="$(printf 'protocol=https\nhost=github.com\n\n' | git credential fill 2>/dev/null | sed -n 's/^password=//p' | head -n 1 || true)"
  if [[ -z "$token" ]]; then
    echo "create-pr.sh: gh is not authenticated and git credential fill returned no GitHub token; run gh auth login" >&2
    exit 1
  fi
  repo_slug="$(printf '%s\n' "$origin_url" | sed -E 's#^git@github\.com:##; s#^https?://github\.com/##; s#\.git$##')"
  owner="${repo_slug%%/*}"
  repo="${repo_slug#*/}"
  if [[ -z "$owner" || -z "$repo" || "$owner" == "$repo_slug" || "$repo" == */* ]]; then
    echo "create-pr.sh: could not parse GitHub owner/repo from origin URL: $origin_url" >&2
    exit 1
  fi
fi

existing_url=""
if [[ "$use_gh" == true ]]; then
  existing_url="$(cd "$repo_root" && gh pr list --head "$branch" --state open --json url --jq '.[0].url // empty')" || {
    echo "create-pr.sh: could not query existing pull requests" >&2
    exit 1
  }
else
  existing_url="$(curl -sS -G \
    -H "Authorization: Bearer $token" \
    -H "Accept: application/vnd.github+json" \
    -H "User-Agent: star-tracker-create-pr" \
    --data-urlencode "state=open" \
    --data-urlencode "head=$owner:$branch" \
    "https://api.github.com/repos/$owner/$repo/pulls" | jq -r '.[0].html_url // empty')" || {
    echo "create-pr.sh: could not query existing pull requests" >&2
    exit 1
  }
fi

git_repo push -u origin "$branch" >&2

if [[ "$use_gh" == true ]]; then
  if [[ -n "$existing_url" ]]; then
    (cd "$repo_root" && GH_PROMPT_DISABLED=1 gh pr edit "$existing_url" \
      --title "$title" \
      --body-file "$body_file") >&2 || {
      echo "create-pr.sh: gh pr edit failed" >&2
      exit 1
    }
    printf '%s\n' "$existing_url"
  else
    pr_url="$(cd "$repo_root" && GH_PROMPT_DISABLED=1 gh pr create \
      --base "$base" \
      --head "$branch" \
      --title "$title" \
      --body-file "$body_file")" || {
      echo "create-pr.sh: gh pr create failed" >&2
      exit 1
    }
    printf '%s\n' "$pr_url"
  fi
else
  api() {
    local method="$1"
    local path="$2"
    local payload="${3:-}"
    local response status body
    if [[ -n "$payload" ]]; then
      response="$(curl -sS -w $'\n%{http_code}' -X "$method" \
        -H "Authorization: Bearer $token" \
        -H "Accept: application/vnd.github+json" \
        -H "Content-Type: application/json" \
        -H "User-Agent: star-tracker-create-pr" \
        --data "$payload" \
        "https://api.github.com/repos/$owner/$repo$path")"
    else
      response="$(curl -sS -w $'\n%{http_code}' -X "$method" \
        -H "Authorization: Bearer $token" \
        -H "Accept: application/vnd.github+json" \
        -H "User-Agent: star-tracker-create-pr" \
        "https://api.github.com/repos/$owner/$repo$path")"
    fi
    status="${response##*$'\n'}"
    body="${response%$'\n'*}"
    if [[ "$status" -lt 200 || "$status" -ge 300 ]]; then
      echo "create-pr.sh: GitHub API $method $path failed (HTTP $status): $body" >&2
      exit 1
    fi
    printf '%s' "$body"
  }

  if [[ -n "$existing_url" ]]; then
    pr_number="${existing_url##*/}"
    payload="$(jq -n --arg title "$title" --rawfile body "$body_file" '{title: $title, body: $body}')"
    updated="$(api PATCH "/pulls/$pr_number" "$payload")"
    printf '%s\n' "$updated" | jq -r '.html_url'
  else
    payload="$(jq -n --arg title "$title" --arg head "$branch" --arg base "$base" --rawfile body "$body_file" \
      '{title: $title, head: $head, base: $base, body: $body}')"
    created="$(api POST "/pulls" "$payload")"
    printf '%s\n' "$created" | jq -r '.html_url'
  fi
fi
