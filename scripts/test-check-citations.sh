#!/usr/bin/env bash
#
# Self-test of scripts/check-citations.sh.
# Inputs: scripts/check-citations.sh .agents/lib/ scripts/lib/ scripts/fixtures/check-citations.txt
#
# Each case builds a git repository with no commit under a temporary directory, writes the files
# its tree names, runs the check against it, and asserts the exit code and, for a failing case,
# the line that names the file, the line the marker starts on, and the identifier. The cases
# stand in scripts/fixtures/check-citations.txt, which says its format. The check is the
# project's own and holds no ADR clause (the design revision of 2026-12-06), so this self-test
# verifies none.
#
# Usage:
#     scripts/test-check-citations.sh
# Exit code 0 when every case passes, 1 otherwise.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/selftest.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/selftest.sh"
CHECK="$ROOT/scripts/check-citations.sh"
TABLE="$ROOT/scripts/fixtures/check-citations.txt"

# notation <text> — the table's notation read: 'ABC:one' is ABC-one, and 'Q~7' is Q-7.
notation() { local text; text="$(table_hyphens "$1")"; printf '%s' "${text//\~/-}"; }

n=0
while IFS= read -r line; do
  table_row "$line" "^(pass|fail) \\| " || continue
  n=$((n + 1))
  IFS=$'\x1f' read -r want needle name steps <<< "${line// | /$'\x1f'}"
  d="$work/case-$n"
  mkdir -p "$d"
  git -C "$d" init -q
  fixture "$d"
  [[ "$steps" != - ]] || steps=""
  while IFS= read -r s; do
    [[ -n "$s" ]] || continue
    read -r op path _ <<< "$s"
    text="${s#"$op $path"}" text="${text# }"
    mkdir -p "$(dirname "$d/$path")"
    case "$op" in
      write) printf '%b\n' "$(notation "$text")" > "$d/$path" ;;
      *) echo "fixture table: unknown step '$op'" >&2; exit 2 ;;
    esac
  done <<< "${steps//; /$'\n'}"
  out="$(bash "$CHECK" --root "$d" 2>&1)"
  code=$?
  table_case "$name" "$want" "$(notation "$needle")" "$code" "$out"
done < "$TABLE"
((n > 0)) || { echo "FAIL: no case read from $TABLE" >&2; failed=$((failed + 1)); }

# A root git cannot read is refused, not passed.
mkdir -p "$work/no-repo"
bash "$CHECK" --root "$work/no-repo" > /dev/null 2>&1
check "a root that is no git repository exits 2" test "$?" -eq 2

# A file git lists that cannot be read fails, unless the run can read it anyway, as root can.
d="$work/unread"
mkdir -p "$d" && git -C "$d" init -q && fixture "$d"
printf 'x\n' > "$d/a.ts" && chmod 000 "$d/a.ts"
if [[ -r "$d/a.ts" ]]; then
  echo "skipped: a file that cannot be read, since this run reads every file"
else
  out="$(bash "$CHECK" --root "$d" 2>&1)"
  code=$?
  check "a file that cannot be read fails" test "$code" -eq 1
  check "a file that cannot be read is named" output_holds "$out" "[citations/files:unread] @ a.ts"
fi
chmod 644 "$d/a.ts"

summary "Citations check self-test"
