#!/usr/bin/env bash
#
# Self-test of scripts/check-comment-width.sh.
#
# Decides no ADR clause and no criterion: a check of the kind AGENTS.md §5 asks for where a
# mistake could have been caught, a comment line review found wider than the 100 columns the code
# and the documents are held to.
#
# Each case builds a git repository in a temporary directory with a Rust source in git's index and
# a TypeScript source not yet in it, whose comments fit, applies the steps of its tree, runs the
# check on it, and asserts the exit code and, for a failing case, the key and the data of the
# finding. The cases stand in scripts/fixtures/check-comment-width.txt, which says its format, so
# that a port of the check is held to them. The table is read twice, the second time against a
# copy of the check that rewords its messages.
#
# Inputs: scripts/check-comment-width.sh .agents/lib/ scripts/lib/ scripts/fixtures/check-comment-width.txt
#
# Usage:
#     scripts/test-check-comment-width.sh
# Exit code 0 when every case passes, 1 otherwise.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/selftest.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/selftest.sh"
CHECK="$ROOT/scripts/check-comment-width.sh"
TABLE="$ROOT/scripts/fixtures/check-comment-width.txt"

# repo <name> — a repository with src/lib.rs, staged, and src/index.ts, new, whose comments fit;
# prints its path.
repo() {
  local dir="$work/$1"
  mkdir -p "$dir/src"
  git -C "$dir" init -q
  printf '/// Adds one.\npub fn add(a: u8) -> u8 {\n    a + 1 // short\n}\n' > "$dir/src/lib.rs"
  printf '/** Adds one. */\nexport const add = (a: number) => a + 1; // short\n' > "$dir/src/index.ts"
  git -C "$dir" add src/lib.rs
  echo "$dir"
}

# words_of <n> — n characters of prose, words of four letters and a space.
words_of() { local s=""; while ((${#s} < $1)); do s+="word "; done; printf '%s' "${s:0:$1}"; }

# expand <text> — the text with each '<prose <n>>' and '<run <n>>' written out.
expand() {
  local text="$1" prose='<prose ([0-9]+)>' run='<run ([0-9]+)>'
  while [[ "$text" =~ $prose ]]; do
    text="${text/"${BASH_REMATCH[0]}"/"$(words_of "${BASH_REMATCH[1]}")"}"
  done
  while [[ "$text" =~ $run ]]; do
    text="${text/"${BASH_REMATCH[0]}"/"$(printf '%*s' "${BASH_REMATCH[1]}" '' | tr ' ' x)"}"
  done
  printf '%s' "$text"
}

# table_cases <prefix> — run each case of the table against $CHECK.
table_cases() {
  local n=0 line want needle name tree s op rest path text d
  while IFS= read -r line; do
    table_row "$line" "^(pass|fail) \\| " || continue
    n=$((n + 1))
    IFS=$'\x1f' read -r want needle name tree <<< "${line// | /$'\x1f'}"
    d="$(repo "$1-$n")"
    fixture "$d"
    [[ "$tree" != - ]] || tree=""
    while IFS= read -r s; do
      [[ -n "$s" ]] || continue
      op="${s%% *}" rest="${s#* }" path="${rest%% *}" text="${rest#* }"
      case "$op" in
        write | tail)
          mkdir -p "$(dirname "$d/$path")"
          printf '%s' "$(expand "$text")" >> "$d/$path"
          [[ "$op" == tail ]] || echo >> "$d/$path" ;;
        rm) rm "${d:?}/$path" ;;
        nogit) rm -rf "${d:?}/.git" ;;
        *) echo "fixture table: unknown step '$op'" >&2; exit 1 ;;
      esac
    done <<< "${tree//; /$'\n'}"
    out="$(bash "$CHECK" --root "$d" 2>&1)"
    table_case "$name" "$want" "$needle" "$?" "$out"
  done < "$TABLE"
  ((n > 0)) || { echo "FAIL: no case read from $TABLE" >&2; failed=$((failed + 1)); }
}

table_cases table

# Every message the table expects, reworded in a copy of the check, its keys and its data kept: the
# table still passes.
copy="$work/reworded/scripts"
mkdir -p "$copy"
cp -R "$ROOT/scripts/lib" "$copy/"
mkdir -p "$work/reworded/.agents"
cp -R "$ROOT/.agents/lib" "$work/reworded/.agents/"
sed -E '/\[comments\//s/ (a|is|no|not|the) / reworded /g' "$CHECK" > "$copy/check-comment-width.sh"
keyed="$(grep -c '\[comments/' "$CHECK")"
check "a copy of the check rewords each message with a key" \
  test "$keyed" -gt 0 -a "$keyed" -eq "$(grep -c ' reworded .*\[comments/' "$copy/check-comment-width.sh")"
CHECK="$copy/check-comment-width.sh"
table_cases reworded

summary "Comment width self-test"
