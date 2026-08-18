#!/usr/bin/env bash
set -Eeuo pipefail

ROOT_DIR="${HIOH_PUBLISH_ROOT:-$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)}"
SOURCE_BRANCH="main"
PUBLISH_BRANCH="gh-pages"
PAGES_BASE_PATH="/hioh/"
PAGES_ORIGIN="https://fanktt.github.io"
PAGES_URL="$PAGES_ORIGIN$PAGES_BASE_PATH"
CHECK_ONLY=false
TEMP_ROOT=""
PUBLISH_TREE=""

fail() {
  printf 'Publishing failed: %s\n' "$*" >&2
  exit 1
}

require_command() {
  command -v "$1" >/dev/null 2>&1 || fail "required command '$1' is not installed"
}

ensure_clean_worktree() {
  local status_output

  status_output="$(git status --porcelain=v1 --untracked-files=all)"
  [[ -z "$status_output" ]] || fail "working tree is not clean; commit or stash local changes before publishing"
}

cleanup() {
  if [[ -n "$PUBLISH_TREE" && -e "$PUBLISH_TREE" ]]; then
    git worktree remove --force "$PUBLISH_TREE" >/dev/null 2>&1 || true
  fi

  if [[ -n "$TEMP_ROOT" && -d "$TEMP_ROOT" ]]; then
    rmdir "$TEMP_ROOT" >/dev/null 2>&1 || true
  fi
}

case "$#:${1-}" in
  0:)
    ;;
  1:--check)
    CHECK_ONLY=true
    ;;
  *)
    fail "usage: $0 [--check]"
    ;;
esac

cd "$ROOT_DIR"

require_command git

[[ "$(git branch --show-current)" == "$SOURCE_BRANCH" ]] \
  || fail "publishing must start from the '$SOURCE_BRANCH' branch"

ensure_clean_worktree

GIT_DIR="$(git rev-parse --git-dir)"
[[ ! -e "$GIT_DIR/MERGE_HEAD" ]] || fail "a merge is in progress"
[[ ! -e "$GIT_DIR/CHERRY_PICK_HEAD" ]] || fail "a cherry-pick is in progress"
[[ ! -e "$GIT_DIR/REVERT_HEAD" ]] || fail "a revert is in progress"
[[ ! -d "$GIT_DIR/rebase-merge" ]] || fail "a rebase is in progress"
[[ ! -d "$GIT_DIR/rebase-apply" ]] || fail "a rebase is in progress"

git remote get-url origin >/dev/null 2>&1 || fail "remote 'origin' is not configured"

printf 'Updating origin/%s and checking that local main is synchronized...\n' "$SOURCE_BRANCH"
git fetch --quiet origin "$SOURCE_BRANCH" \
  || fail "could not fetch origin/$SOURCE_BRANCH"

local_head="$(git rev-parse HEAD)"
remote_head="$(git rev-parse "refs/remotes/origin/$SOURCE_BRANCH" 2>/dev/null)" \
  || fail "remote-tracking branch origin/$SOURCE_BRANCH is unavailable"
[[ "$local_head" == "$remote_head" ]] \
  || fail "local main must match origin/main before publishing"

pages_remote_status=0
git ls-remote --exit-code --heads origin "$PUBLISH_BRANCH" >/dev/null 2>&1 \
  || pages_remote_status=$?

case "$pages_remote_status" in
  0)
    git fetch --quiet origin "$PUBLISH_BRANCH" \
      || fail "could not fetch origin/$PUBLISH_BRANCH"
    PAGES_BASE_REF="refs/remotes/origin/$PUBLISH_BRANCH"
    PAGES_PARENT_SHA="$(git rev-parse "$PAGES_BASE_REF")"
    ;;
  2)
    PAGES_BASE_REF=""
    PAGES_PARENT_SHA=""
    ;;
  *)
    fail "could not inspect origin/$PUBLISH_BRANCH"
    ;;
esac

if [[ "$CHECK_ONLY" == true ]]; then
  printf 'Publishing prerequisites passed for %s.\n' "$ROOT_DIR"
  exit 0
fi

require_command gh
require_command curl
require_command cmp

gh auth status --hostname github.com >/dev/null 2>&1 \
  || fail "GitHub CLI is not authenticated; run 'gh auth login'"
REPOSITORY="$(gh repo view --json nameWithOwner --jq .nameWithOwner 2>/dev/null)" \
  || fail "could not determine the GitHub repository"

printf '\nRunning the complete local verification sequence...\n'
HIOH_BASE_PATH="$PAGES_BASE_PATH" "$ROOT_DIR/scripts/verify.sh" \
  || fail "verification did not pass; no Pages update was attempted"

ensure_clean_worktree
DIST_DIR="$ROOT_DIR/web/dist"
[[ -s "$DIST_DIR/index.html" ]] || fail "web build did not produce web/dist/index.html"
grep --fixed-strings --quiet "$PAGES_BASE_PATH" "$DIST_DIR/index.html" \
  || fail "web/dist/index.html does not contain the '$PAGES_BASE_PATH' project base path"

TEMP_ROOT="$(mktemp -d "${TMPDIR:-/tmp}/hioh-pages.XXXXXX")"
PUBLISH_TREE="$TEMP_ROOT/site"
trap cleanup EXIT

if [[ -n "$PAGES_BASE_REF" ]]; then
  git worktree add --detach "$PUBLISH_TREE" "$PAGES_BASE_REF" \
    || fail "could not create a temporary gh-pages worktree"
else
  git worktree add --detach "$PUBLISH_TREE" HEAD \
    || fail "could not create a temporary publishing worktree"
fi

git -C "$PUBLISH_TREE" rm -r --ignore-unmatch -- . >/dev/null
git -C "$PUBLISH_TREE" clean -fdx >/dev/null
cp -R "$DIST_DIR"/. "$PUBLISH_TREE"/
touch "$PUBLISH_TREE/.nojekyll"
git -C "$PUBLISH_TREE" add --all

staged_files="$(git -C "$PUBLISH_TREE" ls-files)"
[[ -n "$staged_files" ]] || fail "web/dist produced no publishable files"

while IFS= read -r staged_file; do
  [[ "$staged_file" != ".git" && "$staged_file" != .git/* ]] \
    || fail "temporary Pages worktree contains a Git metadata path"
  [[ "$staged_file" == ".nojekyll" || -e "$DIST_DIR/$staged_file" || -L "$DIST_DIR/$staged_file" ]] \
    || fail "temporary Pages worktree contains a file outside web/dist: $staged_file"
done <<< "$staged_files"

if [[ -n "$PAGES_PARENT_SHA" ]] && git -C "$PUBLISH_TREE" diff --cached --quiet; then
  site_commit="$PAGES_PARENT_SHA"
else
  site_tree="$(git -C "$PUBLISH_TREE" write-tree)"
  if [[ -n "$PAGES_PARENT_SHA" ]]; then
    site_commit="$(git -C "$PUBLISH_TREE" commit-tree "$site_tree" -p "$PAGES_PARENT_SHA" -m "chore: publish web site")"
  else
    site_commit="$(git -C "$PUBLISH_TREE" commit-tree "$site_tree" -m "chore: publish web site")"
  fi
  git -C "$PUBLISH_TREE" reset --hard "$site_commit" >/dev/null
fi

printf '\nPushing only the generated site to %s...\n' "$PUBLISH_BRANCH"
if [[ -n "$PAGES_PARENT_SHA" ]]; then
  git -C "$PUBLISH_TREE" push \
    --force-with-lease="refs/heads/$PUBLISH_BRANCH:$PAGES_PARENT_SHA" \
    origin "$site_commit:refs/heads/$PUBLISH_BRANCH" \
    || fail "gh-pages changed while publishing; no remote update was forced"
else
  git -C "$PUBLISH_TREE" push \
    --force-with-lease="refs/heads/$PUBLISH_BRANCH:" \
    origin "$site_commit:refs/heads/$PUBLISH_BRANCH" \
    || fail "could not create gh-pages safely"
fi

printf 'Configuring GitHub Pages to use %s at the branch root...\n' "$PUBLISH_BRANCH"
if ! gh api --method PUT "repos/$REPOSITORY/pages" --input - >/dev/null <<JSON
{"build_type":"legacy","source":{"branch":"$PUBLISH_BRANCH","path":"/"}}
JSON
then
  fail "could not configure GitHub Pages for $PUBLISH_BRANCH at /"
fi

pages_config="$(gh api "repos/$REPOSITORY/pages" --jq '[.build_type, .source.branch, .source.path] | @tsv')" \
  || fail "could not read the GitHub Pages configuration after publishing"
[[ "$pages_config" == $'legacy\t'$PUBLISH_BRANCH$'\t/' ]] \
  || fail "GitHub Pages is not configured for legacy $PUBLISH_BRANCH at /"

if ! gh api --method POST "repos/$REPOSITORY/pages/builds" >/dev/null; then
  fail "could not request a GitHub Pages build"
fi

PAGES_CHECK_URL="$PAGES_URL?hioh_commit=$site_commit"
printf 'Waiting for %s to serve commit %s...\n' "$PAGES_CHECK_URL" "$site_commit"
published_file="$TEMP_ROOT/published-file"

published_site_matches_build() {
  local local_file
  local relative_file
  local published_url

  curl --fail --silent --show-error --location --max-time 15 \
    --output "$published_file" "$PAGES_URL?test=1&hioh_commit=$site_commit" \
    && cmp -s "$DIST_DIR/index.html" "$published_file" || return 1

  while IFS= read -r -d '' local_file; do
    relative_file="${local_file#"$DIST_DIR"/}"
    if [[ "$relative_file" == "index.html" ]]; then
      published_url="$PAGES_CHECK_URL"
    else
      published_url="$PAGES_URL$relative_file"
      curl --fail --silent --show-error --location --max-time 15 \
        --output "$published_file" "$published_url" || return 1
      cmp -s "$local_file" "$published_file" || return 1
      published_url="$PAGES_URL$relative_file?hioh_commit=$site_commit"
    fi
    curl --fail --silent --show-error --location --max-time 15 \
      --output "$published_file" "$published_url" || return 1
    cmp -s "$local_file" "$published_file" || return 1
  done < <(find "$DIST_DIR" -type f -print0)
}

pages_verified=false
for attempt in $(seq 1 36); do
  if published_site_matches_build; then
    pages_verified=true
    break
  fi
  printf 'Pages is not serving the generated site yet (attempt %s/36).\n' "$attempt"
  if (( attempt < 36 )); then
    sleep 10
  fi
done
[[ "$pages_verified" == true ]] \
  || fail "the published Pages URL did not serve the generated site"

run_published_playwright() {
  env CI=1 HIOH_BASE_URL="$PAGES_ORIGIN" HIOH_BASE_PATH="$PAGES_BASE_PATH" \
    HIOH_PUBLISHED_COMMIT="$site_commit" \
    HIOH_PUBLISHED_RUN="$site_commit-$RANDOM" \
    pnpm --dir "$ROOT_DIR/web" exec playwright test "$@"
}

printf 'Waiting for a browser session-start smoke test against %s...\n' "$PAGES_URL"
browser_verified=false
for attempt in $(seq 1 12); do
  if run_published_playwright tests/app.spec.ts --grep "starts the default Box Session"; then
    browser_verified=true
    break
  fi
  printf 'Published browser assets are still converging (attempt %s/12).\n' "$attempt"
  if (( attempt < 12 )); then
    sleep 10
  fi
done
[[ "$browser_verified" == true ]] \
  || fail "the published Pages browser smoke test did not pass"

printf 'Running Playwright checks against %s...\n' "$PAGES_URL"
run_published_playwright \
  || fail "published-site Playwright verification failed"

printf '\nPublished %s and verified %s\n' "$site_commit" "$PAGES_URL"
