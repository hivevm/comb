#!/usr/bin/env bash
#
# GitHub login check of the Dev Container (DEV-gh-login-kept-on-host).
#
# DEV-gh-login-kept-on-host keeps the container's GitHub login in the host's ~/.config/gh, so that
# a rebuild does not lose it. nuc's rules devcontainer/* hold the rest of the definition and know
# nothing of the login. This check reads .devcontainer/devcontainer.json and fails on a definition
# that breaks one of the three clauses:
#
#   1. Mount: one entry of 'mounts' bind-mounts the host's
#      '${localEnv:HOME}${localEnv:USERPROFILE}/.config/gh' at '/home/vscode/.config/gh'. The
#      entry's options are split at commas, the source and the target are read under any of their
#      names, and the entry is 'type=bind' and not read-only. A mount written in the object form
#      is not read and fails. [devcontainer/gh-login:mount]
#   2. Source: the initializeCommand runs 'mkdir' on that source, quoted or not, so that the host
#      user owns it. Without it the engine creates the source as root. A longer path than the
#      source does not count. [devcontainer/gh-login:init]
#   3. Credentials: the postStartCommand runs 'gh auth setup-git' with '--force', which makes gh
#      git's credential helper even while nobody is logged in. [devcontainer/gh-login:credentials]
#
# A value is read from its top-level key to the next top-level key, whatever its form: a string,
# an array, or an object. devcontainer.json allows comments, so full-line '//' comments are dropped
# before reading; a trailing comment is read as content. A tree without the definition has no Dev
# Container to hold the login, and the check passes and says so. Whether the file is JSON at all
# is left to nuc's rule devcontainer/definition. The file is small and hand-written, and no JSON
# parser is guaranteed on PATH.
#
# Pure bash + coreutils/grep/awk/sed. Usage:
#     scripts/check-devcontainer-gh-login.sh [--root <dir>]
# The root defaults to this repository; scripts/test-check-devcontainer-gh-login.sh passes
# fixtures.
# Exit code 0 when the check passes, 1 otherwise, and 2 on an argument it does not read or a root
# that is no directory.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/bash.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/bash.sh"
# shellcheck source-path=SCRIPTDIR source=../.agents/lib/root.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/root.sh"
usage="scripts/check-devcontainer-gh-login.sh [--root <dir>]"
enter_root "${BASH_SOURCE[0]}" "$usage" "$@"
rest_args "${BASH_SOURCE[0]}" "$usage" 0 "${ARGS[@]}"
CONFIG=".devcontainer/devcontainer.json"
# shellcheck disable=SC2016  # the variables are devcontainer.json's, not the shell's
GH_SOURCE='${localEnv:HOME}${localEnv:USERPROFILE}/.config/gh'
GH_TARGET='/home/vscode/.config/gh'

# uncommented <file> — the file without its full-line '//' comments.
uncommented() { grep -vE '^[[:space:]]*//' "$1"; }

# top_level_value <file> <key> — the text after the top-level key up to the next top-level key or
# the end, whatever its value holds. A top-level key is a string at depth 1 that opens the file's
# object or follows a comma there. Strings are skipped with their escapes, so a brace inside one,
# such as '${containerWorkspaceFolder}', counts for nothing.
top_level_value() {
  uncommented "$1" | awk -v want="$2" '
    { text = text $0 "\n" }
    END {
      n = length(text)
      for (i = 1; i <= n; i++) {
        c = substr(text, i, 1)
        if (in_string) {
          if (c == "\\") { s = s c substr(text, i + 1, 1); i++ }
          else if (c == "\"") {
            in_string = 0
            if (is_key) { capture = (s == want); is_key = 0; continue }
          } else s = s c
          if (capture && !is_key) printf "%s", (c == "\\" ? substr(text, i - 1, 2) : c)
          continue
        }
        if (c == "\"") { in_string = 1; s = ""; is_key = (depth == 1 && expect_key); expect_key = 0 }
        else if (c == "{" || c == "[") { depth++; if (depth == 1) expect_key = 1 }
        else if (c == "}" || c == "]") depth--
        else if (c == "," && depth == 1) expect_key = 1
        if (capture && !is_key) printf "%s", c
      }
    }'
}

if [[ ! -f "$ROOT/$CONFIG" ]]; then
  echo "GitHub login check passed: no $CONFIG, so no Dev Container keeps a login (DEV-gh-login-kept-on-host). [devcontainer/gh-login:unbound]"
  exit 0
fi

errors=()

# 1. Mount: each string of the mounts array is one mount, its options split at commas.
gh_mounted=0
while IFS= read -r entry; do
  gh_source=0 gh_target=0 gh_bind=0 gh_readonly=0
  IFS=',' read -ra options <<< "${entry//\"/}"
  for option in "${options[@]}"; do
    case "$option" in
      source="$GH_SOURCE" | src="$GH_SOURCE") gh_source=1 ;;
      target="$GH_TARGET" | dst="$GH_TARGET" | destination="$GH_TARGET") gh_target=1 ;;
      type=bind) gh_bind=1 ;;
      readonly | ro | readonly=true | ro=true | readonly=1 | ro=1) gh_readonly=1 ;;
    esac
  done
  ((gh_source && gh_target && gh_bind && !gh_readonly)) && gh_mounted=1
done < <(top_level_value "$ROOT/$CONFIG" mounts | tr -d ' \t\n' | grep -oE '"[^"]*"')
((gh_mounted)) \
  || errors+=("$CONFIG: mounts does not bind-mount '$GH_SOURCE' at '$GH_TARGET' — the GitHub login made in the container is lost with every rebuild (DEV-gh-login-kept-on-host clause 1) [devcontainer/gh-login:mount]")

# 2. Source: the source, its quotes dropped, stands for a token, so that a longer path does not
# match.
init="$(top_level_value "$ROOT/$CONFIG" initializeCommand | sed 's/\\"//g' | tr '\t\n' '  ')"
init="${init//"$GH_SOURCE"/@source@}"
[[ "$init" =~ mkdir([[:space:]]+-[[:alnum:]]+)*[[:space:]]+@source@([^[:alnum:]_./-]|$) ]] \
  || errors+=("$CONFIG: initializeCommand does not create '$GH_SOURCE' — the engine would create the mount's source owned by root (DEV-gh-login-kept-on-host clause 2) [devcontainer/gh-login:init]")

# 3. Credentials: the value's whitespace is collapsed. The entry's string is quoted, so the flag
# must stand between the command and its closing quote.
post="$(top_level_value "$ROOT/$CONFIG" postStartCommand | tr '\t\n' '  ' | tr -s ' ')"
[[ "$post" =~ gh\ auth\ setup-git[^\"]*--force ]] \
  || errors+=("$CONFIG: postStartCommand does not run 'gh auth setup-git' with '--force' — git would not take its GitHub credentials from gh, or the start fails while nobody is logged in (DEV-gh-login-kept-on-host clause 3) [devcontainer/gh-login:credentials]")

if ((${#errors[@]})); then
  echo "GitHub login check FAILED (DEV-gh-login-kept-on-host):" >&2
  printf '  - %s\n' "${errors[@]}" >&2
  exit 1
fi

echo "GitHub login check passed (the host's .config/gh mounted, created before the container, and git's credential helper set up on every start). [devcontainer/gh-login:passed]"
exit 0
