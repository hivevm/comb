#!/usr/bin/env bash
#
# Citations check: no `Verifies:` marker names one identifier twice.
#
# The project's own check beside the rule traceability/citations of nuc, which lets
# such a marker through. Two acceptances that moved citations to a successor by a map of old to
# new identifiers left three lists that named one ADR twice, each wrapped over two lines (the
# design revision of 2026-12-06). This check can go once the template's traceability check
# refuses the case.
#
# It reads every file git tracks or would track under the root that is not Markdown, as
# that rule does, and reads a marker as it does: the word 'Verifies', a colon,
# and identifiers of scripts/lib/adr.sh's form separated by spaces or commas, anywhere in a line,
# ending at the first word of another form. Where the list reaches the end of its line and the
# line starts with a comment opener, '//', '///', '//!', '*', or '#', it goes on over the next
# lines of that opener: one whose text starts with identifiers after a list that ended in a comma,
# or one whose text is identifiers alone. A list wrapped at the width of a comment is read whole;
# a line of prose after it is not.
#
# A marker that names one identifier twice fails, naming the file, the line the marker starts on,
# and the identifier, the key '[citations/verifies:twice]'. Two markers that each name one once
# pass. A file git lists that cannot be read fails, '[citations/files:unread]', and so does a tree
# in which the check reads no marker at all, '[citations/markers:none]': a check that reads
# nothing would pass. A doc comment that lists identifiers in parentheses is no marker.
#
# Pure bash + git + coreutils/awk. Usage:
#     scripts/check-citations.sh [--root <dir>]
# The root defaults to this repository; scripts/test-check-citations.sh passes fixtures.
# Exit code 0 when the check passes, 1 otherwise, 2 on a root git cannot read.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/bash.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/bash.sh"
# shellcheck source-path=SCRIPTDIR source=lib/adr.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/adr.sh"
# shellcheck source-path=SCRIPTDIR source=../.agents/lib/root.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/root.sh"
usage="scripts/check-citations.sh [--root <dir>]"
enter_root "${BASH_SOURCE[0]}" "$usage" "$@"
set -- "${ARGS[@]}"
rest_args "${BASH_SOURCE[0]}" "$usage" 0 "$@"

files="$(git ls-files --cached --others --exclude-standard 2>/dev/null)" \
  || { echo "check-citations.sh: git cannot read $ROOT" >&2; exit 2; }

failures=0
markers=0
while IFS= read -r file; do
  [[ -n "$file" && -f "$file" ]] || continue
  case "$file" in *.md) continue ;; esac
  if [[ ! -r "$file" ]]; then
    echo "$file cannot be read [citations/files:unread]"
    failures=$((failures + 1))
    continue
  fi
  # A binary file holds no marker: grep -I reads a text file only, and exits 1 on a binary one.
  grep -IqF 'Verifies:' "$file"
  case $? in
    0) ;;
    1) continue ;;
    *) echo "$file cannot be read [citations/files:unread]"; failures=$((failures + 1)); continue ;;
  esac
  found="$(awk -v file="$file" -v id="$ADR_ID_RE" '
    BEGIN { list = id "([ \t,]+" id ")*"; opens = "^[ \t]*(//[/!]?|[*]|#)" }
    # Counts each identifier of the list text `l`.
    function take(l,   n, i, p) { n = split(l, p, /[ \t,]+/); for (i = 1; i <= n; i++) if (p[i] != "") seen[p[i]]++ }
    # Whether the text after a list, `t`, reaches the end of its line, a comma aside.
    function ends(t) { return t ~ /^[ \t]*,?[ \t]*$/ }
    function report(   i) {
      for (i in seen) if (seen[i] > 1) printf "%s:%d names %s twice [citations/verifies:twice]\n", file, start, i
      split("", seen); inside = 0
    }
    {
      sub(/\r$/, "")
      if (inside) {
        if (match($0, opens "[ \t]*")) {
          o = substr($0, RSTART, RLENGTH); gsub(/[ \t]/, "", o); body = substr($0, RSTART + RLENGTH)
          if (o == mark && match(body, "^" list)) {
            l = substr(body, 1, RLENGTH); t = substr(body, RLENGTH + 1)
            if (comma || ends(t)) {
              take(l); comma = (t ~ /^[ \t]*,/)
              if (ends(t)) next
              report(); next
            }
          }
        }
        report()
      }
      if (match($0, "Verifies:[ \t]*" list)) {
        markers++; start = NR
        l = substr($0, RSTART, RLENGTH); sub(/^Verifies:[ \t]*/, "", l); take(l)
        t = substr($0, RSTART + RLENGTH); comma = (t ~ /^[ \t]*,/)
        mark = ""
        if (match($0, opens)) { mark = substr($0, RSTART, RLENGTH); gsub(/[ \t]/, "", mark) }
        if (mark != "" && ends(t)) inside = 1; else report()
      }
    }
    END { if (inside) report(); printf "markers %d\n", markers }
  ' "$file")" || { echo "$file cannot be read [citations/files:unread]"; failures=$((failures + 1)); continue; }
  [[ "$found" =~ markers\ ([0-9]+)$ ]] \
    || { echo "$file cannot be read [citations/files:unread]"; failures=$((failures + 1)); continue; }
  markers=$((markers + BASH_REMATCH[1]))
  found="${found%markers *}"
  found="${found%$'\n'}"
  if [[ -n "$found" ]]; then
    printf '%s\n' "$found"
    failures=$((failures + $(wc -l <<< "$found")))
  fi
done <<< "$files"

if ((markers == 0)); then
  echo "$ROOT holds no Verifies marker the check reads [citations/markers:none]"
  failures=$((failures + 1))
fi
if ((failures)); then
  echo "Citations check FAILED: $failures finding(s)." >&2
  exit 1
fi
echo "Citations check passed: no Verifies marker names one identifier twice."
