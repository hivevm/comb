#!/usr/bin/env bash
#
# Comment width: a comment line is at most 100 columns, the width Prettier's `printWidth`
# (.prettierrc.json) holds the code to and the rule docs/prose-width of nuc holds
# Markdown prose to. Prettier and rustfmt on stable leave a comment as written, and nothing formats
# the comments of shell, YAML, or TOML, so without this check only review sees one that runs past.
#
# The files are those git lists, tracked or new and not ignored, so that node_modules/, target/,
# dist/, the engine wasm-pack writes into packages/comb/wasm/, and a session's .scratch/ stay out
# as git leaves them out; a file .gitattributes marks 'linguist-generated' is written by a tool and
# not read either. Of them, the check reads two families:
#   - `//` and `/*`: every `.rs` and `.ts` file, and every `devcontainer.json`, JSON with comments;
#   - `#`: every `.sh`, `.yml`, `.yaml`, and `.toml` file, every `Dockerfile`, every `CODEOWNERS`,
#     and every file under `.githooks/`, scripts with no extension, but the hooks the blob list
#     there pins: they are another repository's files, which no edit may wrap (scripts/lib/pin.sh).
#     The other files of the template a take-up brings are held as the project's own.
#
# A comment line of the `//` family is:
#   - a line whose first characters after its indentation are `//`, which takes in the doc
#     comments `///` and `//!`;
#   - a line whose first characters after its indentation are `/*`, which takes in `/**` and `/*!`,
#     and every line after it up to and including the one that holds `*/`.
# A comment line of the `#` family is a line whose first character after its indentation is `#`,
# but a shebang, a first line that starts with `#!`. A shell comment in a workflow's `run: |` block
# is such a line too, and is read.
# A comment after code on the same line is not read: the line is code, and its width is the
# formatter's. So a `#` inside a string, such as `echo "# …"` or `key = "# …"`, is never a comment
# line. A string literal is code too, but one over lines, a template literal, a raw string, a
# heredoc, or a YAML block, whose line begins with a comment marker is read as a comment: the check
# reads lines, not the language. A heredoc's `#` line is a comment of the file it writes.
# The '# Inputs:' line of a self-test passes at any width: `nuc gate`, which the hooks run, reads
# its paths from that one line, so it cannot wrap.
#
# Columns are characters, not bytes, so an em dash is one column, as docs/prose-width counts them.
# A line that cannot break passes, as in docs/prose-width: one whose text after the comment marker
# (and before a closing `*/`) holds no space outside its Markdown links, such as a URL standing on
# a line of its own.
#
# A root git cannot list, or one where it lists no `.rs` file or no `.ts` file, fails: a check
# that reads no file passes everything.
#
# Each finding ends in its key, the rule and a reason word, such as `[comments/width:wide]`, and so
# does the line of a pass, `[comments/width:fits]`, which counts the files read; the cases stand in
# scripts/fixtures/check-comment-width.txt.
#
# Pure bash, coreutils, sed, and git.
#
# Usage:
#     scripts/check-comment-width.sh [--root <dir>]
# The root defaults to this repository; scripts/test-check-comment-width.sh passes fixtures.
# Exit code 0 when every comment line fits, 1 otherwise.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/bash.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/bash.sh"
# shellcheck source-path=SCRIPTDIR source=../.agents/lib/root.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/root.sh"
# shellcheck source-path=SCRIPTDIR source=../.agents/lib/pin.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/pin.sh"
usage="scripts/check-comment-width.sh [--root <dir>]"
enter_root "${BASH_SOURCE[0]}" "$usage" "$@"
set -- "${ARGS[@]}"
rest_args "${BASH_SOURCE[0]}" "$usage" 0 "$@"
LC_ALL=C.UTF-8
export LC_ALL

fail() {
  echo "Comment width check FAILED: $1" >&2
  exit 1
}

git -C "$ROOT" rev-parse --is-inside-work-tree > /dev/null 2>&1 \
  || fail "$ROOT is not a git repository — git lists the files the check reads. [comments/files:norepository]"

mapfile -t pinned < <(pinned_files "$ROOT")
files=()
rust=0 typescript=0
# The listing is NUL-separated, so that git does not quote a path that holds a character beyond
# ASCII, which would then name no file.
while IFS= read -r -d '' rel; do
  [[ -n "$rel" && -f "$ROOT/$rel" ]] || continue
  for hook in "${pinned[@]}"; do [[ "$rel" == "$hook" ]] && continue 2; done
  case "$(git -C "$ROOT" check-attr linguist-generated -- "$rel")" in
    *": set" | *": true") continue ;;
  esac
  files+=("$rel")
  case "$rel" in
    *.rs) rust=$((rust + 1)) ;;
    *.ts) typescript=$((typescript + 1)) ;;
  esac
done < <(git -C "$ROOT" ls-files -z --cached --others --exclude-standard -- '*.rs' '*.ts' \
  ':(glob)**/devcontainer.json' '*.sh' '*.yml' '*.yaml' '*.toml' ':(glob)**/Dockerfile' \
  ':(glob)**/CODEOWNERS' '.githooks/*' | sort -zu)

((rust)) || fail "git lists no .rs file under $ROOT, so no Rust comment is read. [comments/files:norust]"
((typescript)) || fail "git lists no .ts file under $ROOT, so no TypeScript comment is read. [comments/files:notypescript]"

errors=()

# can_break <line> — whether a comment line holds a space outside its links once its indentation,
# its comment marker (`//`, `/*`, `*`, or `#`), and a closing `*/` are taken off; a line that holds
# none cannot break.
can_break() {
  local body
  body="$(sed -E -e 's/^[[:space:]]*(\/\/+!?|\/\*+!?|\*+|#+)?[[:space:]]*//' \
    -e 's/[[:space:]]*\*+\/[[:space:]]*$//' \
    -e ':a' -e 's/(\[[^] ]*) ([^]]*\]\()/\1_\2/' -e 'ta' <<< "$1")"
  [[ "$body" == *" "* ]]
}

for rel in "${files[@]}"; do
  n=0 block=0 hash=0
  case "$rel" in
    *.sh | *.yml | *.yaml | *.toml | Dockerfile | */Dockerfile | CODEOWNERS | */CODEOWNERS) hash=1 ;;
    .githooks/*) hash=1 ;;
  esac
  while IFS= read -r line || [[ -n "$line" ]]; do
    n=$((n + 1))
    comment=0
    if ((hash)); then
      [[ "$line" =~ ^[[:space:]]*# ]] && comment=1
      ((n == 1)) && [[ "$line" == "#!"* ]] && comment=0
    elif ((block)); then
      comment=1
      [[ "$line" == *"*/"* ]] && block=0
    elif [[ "$line" =~ ^[[:space:]]*// ]]; then
      comment=1
    elif [[ "$line" =~ ^[[:space:]]*/\* ]]; then
      comment=1
      [[ "${line#*/\*}" == *"*/"* ]] || block=1
    fi
    ((comment && ${#line} > 100)) || continue
    [[ "${rel##*/}" == test-*.sh && "$line" == "# Inputs:"* ]] && continue
    can_break "$line" \
      && errors+=("$rel:$n: ${#line} columns — wrap the comment at 100 (a URL that does not fit stands on a line of its own) [comments/width:wide]")
  done < "$ROOT/$rel"
done

if ((${#errors[@]})); then
  echo "Comment width check FAILED:"
  printf '  - %s\n' "${errors[@]}"
  echo
  echo "${#errors[@]} comment line(s) wider than 100 columns."
  exit 1
fi

echo "Comment width check passed: every comment line of ${#files[@]} files, $rust Rust and $typescript TypeScript among them, is at most 100 columns. [comments/width:fits]"
