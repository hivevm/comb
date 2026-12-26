#!/usr/bin/env bash
#
# Self-test of scripts/check-devcontainer-gh-login.sh.
# Verifies: DEV-gh-login-kept-on-host
#
# Each case builds a fixture under a temporary directory, a devcontainer.json with comments whose
# mounts, initializeCommand, and postStartCommand are those of the repository's own. It applies the
# steps of the case, runs the check against the fixture, and asserts the exit code and, for a
# failing case, the key of the finding. The cases stand in
# scripts/fixtures/check-devcontainer-gh-login.txt, which says its format: the baseline passes,
# and each failing case breaks one clause of DEV-gh-login-kept-on-host. Two cases stay here: the
# base tree, and a tree without a Dev Container, which no step of the table writes.
#
# Inputs: scripts/check-devcontainer-gh-login.sh .agents/lib/ scripts/fixtures/check-devcontainer-gh-login.txt
#
# Usage:
#     scripts/test-check-devcontainer-gh-login.sh
# Exit code 0 when every case passes, 1 otherwise.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/selftest.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/selftest.sh"
CHECK="$ROOT/scripts/check-devcontainer-gh-login.sh"
TABLE="$ROOT/scripts/fixtures/check-devcontainer-gh-login.txt"

# The mounts, the initializeCommand, and the postStartCommand that keep the GitHub login on the
# host, as the repository's own write them.
# shellcheck disable=SC2016  # the variables are devcontainer.json's, not the shell's
GH_SOURCE='${localEnv:HOME}${localEnv:USERPROFILE}/.config/gh'
GH_TARGET='/home/vscode/.config/gh'
# shellcheck disable=SC2016  # the variables are devcontainer.json's, not the shell's
MOUNTS='[ "source=${localEnv:HOME}${localEnv:USERPROFILE}/.claude,target=/home/vscode/.claude,type=bind", "source='"$GH_SOURCE"',target='"$GH_TARGET"',type=bind" ]'
# shellcheck disable=SC2016  # the variables are devcontainer.json's, not the shell's
INIT='"(mkdir \"${localEnv:HOME}${localEnv:USERPROFILE}/.config\" || cd .) && (mkdir \"'"$GH_SOURCE"'\" || cd .) && exit 0"'
DRIVER="merge.adr-index.driver '.githooks/merge-adr-index %O %A %B %S %X %Y'"
POST='{ "hooks": "git config core.hooksPath .githooks", "merge": "git config merge.ff false && git config pull.ff only", "index": "git config '"$DRIVER"'", "credentials": "gh auth setup-git --hostname github.com --force" }'

# config <dir> [extra json lines...] — write devcontainer.json with the mounts, initializeCommand,
# and postStartCommand that mounts, init, and post hold, none where one is empty, and, before the
# features block, any extra top-level lines given.
config() {
  local dir="$1"; shift
  mkdir -p "$dir/.devcontainer"
  {
    echo '{'
    echo '  "name": "fixture",'
    echo '  // A comment: the login is kept on the host.'
    echo '  "image": "mcr.microsoft.com/devcontainers/base:debian",'
    [[ -z "$mounts" ]] || echo "  \"mounts\": $mounts,"
    [[ -z "$init" ]] || echo "  \"initializeCommand\": $init,"
    [[ -z "$post" ]] || echo "  \"postStartCommand\": $post,"
    printf '  %s\n' "$@"
    echo '  "features": {'
    echo '    "ghcr.io/devcontainers/features/github-cli:1": {}'
    echo '  },'
    echo '  "customizations": { "vscode": { "extensions": [] } }'
    echo '}'
  } > "$dir/.devcontainer/devcontainer.json"
}

# --- cases read from the fixture table ----------------------------------------------------

# Each step writes devcontainer.json again and keeps the changes of the steps before it.
n=0
while IFS= read -r line; do
  table_row "$line" "^(pass|fail) \\| " || continue
  n=$((n + 1))
  IFS=$'\x1f' read -r want needle name tree <<< "${line// | /$'\x1f'}"
  d="$work/table-$n" mounts="$MOUNTS" init="$INIT" post="$POST" extras=()
  config "$d"
  [[ "$tree" != - ]] || tree=""
  while IFS= read -r s; do
    [[ -n "$s" ]] || continue
    read -r op arg <<< "$s"
    case "$op" in
      mounts) mounts="$arg" ;;
      init) init="$arg" ;;
      post) post="$arg" ;;
      extra) extras+=("$arg") ;;
      *) echo "fixture table: unknown step '$op'" >&2; exit 1 ;;
    esac
    config "$d" "${extras[@]}"
  done <<< "${tree//; /$'\n'}"
  out="$(bash "$CHECK" --root "$d" 2>&1)"
  table_case "$name" "$want" "$needle" "$?" "$out"
done < "$TABLE"
((n > 0)) || { echo "FAIL: no case read from $TABLE" >&2; failed=$((failed + 1)); }

# --- cases no row can show -----------------------------------------------------------------

# The base tree passes, the one every row starts from.
mounts="$MOUNTS" init="$INIT" post="$POST"
config "$work/base"
out="$(bash "$CHECK" --root "$work/base" 2>&1)"
table_case "the base tree" pass "devcontainer/gh-login:passed" "$?" "$out"

# A tree without a Dev Container has no login to keep: the check passes and says so.
mkdir -p "$work/unbound"
out="$(bash "$CHECK" --root "$work/unbound" 2>&1)"
table_case "a tree without a Dev Container" pass "devcontainer/gh-login:unbound" "$?" "$out"

# --- summary -------------------------------------------------------------------------------

summary "GitHub login self-test"
