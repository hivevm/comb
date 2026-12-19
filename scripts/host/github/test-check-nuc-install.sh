#!/usr/bin/env bash
#
# Self-test of scripts/host/github/check-nuc-install.sh.
#
# Each case copies this repository's .github/nuc/, the installer of nuc and the release's
# checksums, into a directory of its own, applies its steps, runs the check against it, and
# asserts the exit code and, for a failing case, the key of the line that names the break and the
# file and the field it names. The cases stand in
# scripts/host/github/fixtures/check-nuc-install.txt, which says its format. The copy as it stands
# passes. The check holds that CI verifies the release it installs against the release's checksums
# (NUC-hooks-run-nuc §4).
#
# Verifies: NUC-hooks-run-nuc
# Inputs: scripts/host/github/check-nuc-install.sh scripts/lib/
#   scripts/host/github/fixtures/check-nuc-install.txt .github/nuc/
#
# Usage:
#     scripts/host/github/test-check-nuc-install.sh
# Exit code 0 when every case passes, 1 otherwise.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../../lib/selftest.sh
source "$(dirname "${BASH_SOURCE[0]}")/../../lib/selftest.sh"
CHECK="$ROOT/scripts/host/github/check-nuc-install.sh"
TABLE="$ROOT/scripts/host/github/fixtures/check-nuc-install.txt"

# stop <message> — a step the table cannot apply stops the self-test.
stop() { echo "fixture table ${TABLE#"$ROOT/"}: $1" >&2; exit 2; }

# step <dir> <step> — apply one step of a case to the copy under the directory.
step() {
  local d="$1" op path text old new content
  read -r op path _ <<< "$2"
  text="${2#"$op $path"}" text="${text# }"
  [[ -n "$path" && "$path" != /* && "$path" != *..* ]] || stop "a step without a path in the tree: $2"
  case "$op" in
    drop)
      grep -qF -- "$text" "$d/$path" 2>/dev/null || stop "'$path' holds no '$text'"
      content="$(grep -vF -- "$text" "$d/$path")"
      printf '%s\n' "$content" > "$d/$path" ;;
    swap)
      [[ "$text" == *' => '* ]] || stop "a swap without ' => ': $2"
      old="${text%% => *}" new="$(printf '%b' "${text#* => }")"
      content="$(cat "$d/$path" 2>/dev/null)"
      [[ "$content" == *"$old"* ]] || stop "'$path' holds no '$old'"
      printf '%s\n' "${content//"$old"/"$new"}" > "$d/$path" ;;
    write) printf '%b\n' "$text" > "$d/$path" ;;
    delete) [[ -f "$d/$path" ]] || stop "'$path' is no file to delete"; rm "$d/$path" ;;
    *) stop "unknown step '$op'" ;;
  esac
}

n=0
while IFS= read -r line; do
  table_row "$line" '^(pass|fail) \| ' || continue
  n=$((n + 1))
  IFS=$'\x1f' read -r want needle name steps <<< "${line// | /$'\x1f'}"
  d="$work/case-$n"
  mkdir -p "$d/.github"
  cp -R "$ROOT/.github/nuc" "$d/.github/nuc"
  [[ "$steps" != - ]] || steps=""
  while IFS= read -r s; do
    [[ -z "$s" ]] || step "$d" "$s"
  done <<< "${steps//; /$'\n'}"
  out="$(bash "$CHECK" --root "$d" 2>&1)"
  code=$?
  table_case "$name" "$want" "$needle" "$code" "$out"
done < "$TABLE"
((n > 0)) || { echo "FAIL: no case read from $TABLE" >&2; failed=$((failed + 1)); }

# A file the check cannot read fails, unless the run can read it anyway, as root can.
for file in install.sh SHA256SUMS; do
  d="$work/unread-$file"
  mkdir -p "$d/.github"
  cp -R "$ROOT/.github/nuc" "$d/.github/nuc"
  chmod 000 "$d/.github/nuc/$file"
  if [[ -r "$d/.github/nuc/$file" ]]; then
    echo "skipped: $file that cannot be read, since this run reads every file"
  else
    key="nuc/installer:unread"
    [[ "$file" == install.sh ]] || key="nuc/sums:unread"
    out="$(bash "$CHECK" --root "$d" 2>&1)"
    code=$?
    check "$file that cannot be read fails" test "$code" -eq 1
    check "$file that cannot be read is named" output_holds "$out" "[$key] @ .github/nuc/$file"
  fi
  chmod 644 "$d/.github/nuc/$file"
done

# An argument the check does not read is refused.
bash "$CHECK" --root "$work" --what > /dev/null 2>&1
check "an argument the check does not read exits 2" test "$?" -eq 2

summary "nuc installer check self-test"
