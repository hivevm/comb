#!/usr/bin/env bash
#
# nuc installer check: .github/nuc/install.sh, the one place that names the nuc release CI
# installs, pins what it fetches, and the release's checksums stand beside it
# (NUC-hooks-run-nuc §4: each job of CI that runs a hook installs nuc from a release, verified
# against the checksums of that release).
#
# The project's own check, as scripts/check-container.sh holds the ShellCheck installer
# (DEV-container-and-ci-share-shellcheck). It reads the installer's pins only: which job of CI
# installs nuc stays with review, as the Enforcement of NUC-hooks-run-nuc says.
#
# It reads the installer without its full-line '#' comments, with its continuation lines joined,
# and fails, naming the file and the field, the URL, or the line, on:
#
#   1. Version: no one assignment 'NUC_VERSION="<n>.<n>.<n>"' [nuc/version:unpinned].
#   2. Commit: no one assignment 'NUC_COMMIT="<40 lower-case hex digits>"' [nuc/commit:unpinned];
#      a URL whose path has no segment '$NUC_COMMIT' or '${NUC_COMMIT}' [nuc/fetch:unpinned]; or no
#      URL that has one [nuc/fetch:none].
#   3. SHA-256: no one assignment 'INSTALLER_SHA256="<64 lower-case hex digits>"'
#      [nuc/digest:unpinned]; no line that runs the installer: one that names install-nuc.sh
#      beside its URLs and the files it writes, or that pipes [nuc/run:none]; no
#      'sha256sum --check' (or '-c') of '$INSTALLER_SHA256' or '${INSTALLER_SHA256}' on a line
#      without '||', a '!', an if, while, or until, or a background '&' [nuc/check:none]; or
#      none before the first line that runs the installer, the part of the check's own line
#      before sha256sum included [nuc/check:late]. What it does not read is left to review: a
#      check that never runs, such as one in a function nobody calls; a run by eval, by a
#      variable, or of the installer fetched under another name; and a script that goes on after a
#      failed check without 'set -e'.
#   4. Checksums: no .github/nuc/SHA256SUMS [nuc/sums:absent]; one with no line [nuc/sums:empty];
#      a line of it that is no '<64 lower-case hex digits>', a space, a space or '*', and a name
#      [nuc/sums:malformed]; or a line that runs the installer without naming SHA256SUMS
#      [nuc/sums:unused].
#
# A file it cannot find or read fails [nuc/installer:absent], [nuc/installer:unread],
# [nuc/sums:unread], since a check that reads nothing passes everything.
#
# Pure bash + coreutils/grep/awk. Usage:
#     .github/scripts/check-nuc-install.sh [--root <dir>]
# The root defaults to this repository; .github/scripts/test-check-nuc-install.sh passes
# fixtures.
# Exit code 0 when the check passes, 1 otherwise, 2 on a wrong call.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../../.agents/lib/bash.sh
source "$(dirname "${BASH_SOURCE[0]}")/../../.agents/lib/bash.sh"
# shellcheck source-path=SCRIPTDIR source=../../.agents/lib/root.sh
source "$(dirname "${BASH_SOURCE[0]}")/../../.agents/lib/root.sh"
usage=".github/scripts/check-nuc-install.sh [--root <dir>]"
enter_root "${BASH_SOURCE[0]}" "$usage" "$@"
set -- "${ARGS[@]}"
rest_args "${BASH_SOURCE[0]}" "$usage" 0 "$@"
INSTALLER=".github/nuc/install.sh"
SUMS=".github/nuc/SHA256SUMS"

errors=()
add_error() { errors+=("$1"); }

# pinned <text> <name> <value pattern> — whether the text assigns the name exactly once, and that
# once as '<name>="<value>"' alone on its line.
pinned() {
  local all
  all="$(grep -cE "(^|[^A-Za-z0-9_])$2=" <<< "$1")"
  ((all == 1)) && grep -qE "^[[:space:]]*$2=\"$3\"[[:space:]]*$" <<< "$1"
}

# 4. Checksums, read whatever the installer holds.
if [[ ! -f "$SUMS" ]]; then
  add_error "$SUMS: not found — the release's checksums stand beside the installer [nuc/sums:absent]"
elif [[ ! -r "$SUMS" ]]; then
  add_error "$SUMS: cannot be read [nuc/sums:unread]"
else
  sums=0 n=0
  while IFS= read -r line || [[ -n "$line" ]]; do
    n=$((n + 1))
    [[ "$line" =~ ^[[:space:]]*$ ]] && continue
    sums=$((sums + 1))
    [[ "$line" =~ ^[0-9a-f]{64}\ [\ *][^[:space:]] ]] \
      || add_error "$SUMS:$n: no '<SHA-256> <name>' line of a release's checksums [nuc/sums:malformed]"
  done < "$SUMS"
  ((sums)) || add_error "$SUMS: names no checksum [nuc/sums:empty]"
fi

if [[ ! -f "$INSTALLER" ]]; then
  add_error "$INSTALLER: not found — it is the one place that names the nuc release CI installs [nuc/installer:absent]"
elif [[ ! -r "$INSTALLER" ]]; then
  add_error "$INSTALLER: cannot be read [nuc/installer:unread]"
else
  # The logical lines without full-line comments, each '<number>\t<text>', the number of its
  # first physical line; a line that ends in '\' goes on on the next.
  lines="$(awk '
    /^[[:space:]]*#/ { if (open) { print start "\t" text; open = 0 }; next }
    {
      line = $0; sub(/\r$/, "", line)
      if (!open) { start = NR; text = "" }
      if (sub(/\\$/, "", line)) { text = text line " "; open = 1; next }
      print start "\t" text line; open = 0
    }
    END { if (open) print start "\t" text }
  ' "$INSTALLER")" || { add_error "$INSTALLER: cannot be read [nuc/installer:unread]"; lines=""; }
  code="$(cut -f2- <<< "$lines")"

  # 1. Version, 2. commit, and 3. the installer's SHA-256.
  pinned "$code" NUC_VERSION '[0-9]+\.[0-9]+\.[0-9]+' \
    || add_error "$INSTALLER: no one NUC_VERSION=\"<n>.<n>.<n>\" — the file names the one release CI installs [nuc/version:unpinned]"
  pinned "$code" NUC_COMMIT '[0-9a-f]{40}' \
    || add_error "$INSTALLER: no one NUC_COMMIT=\"<40 hex digits>\" — the installer is fetched by the release's commit [nuc/commit:unpinned]"
  pinned "$code" INSTALLER_SHA256 '[0-9a-f]{64}' \
    || add_error "$INSTALLER: no one INSTALLER_SHA256=\"<64 hex digits>\" — the installer is checked against it [nuc/digest:unpinned]"

  # 2. Every URL fetched by the commit.
  by_commit=0
  while IFS= read -r url; do
    [[ -n "$url" ]] || continue
    if [[ "$url" =~ /(\$NUC_COMMIT|\$\{NUC_COMMIT\})(/|$) ]]; then
      by_commit=$((by_commit + 1))
    else
      add_error "$INSTALLER: fetches '$url', not by NUC_COMMIT — nothing is fetched by a tag or a branch [nuc/fetch:unpinned]"
    fi
  done < <(grep -oE "[A-Za-z][A-Za-z0-9+.-]*://[^[:space:]\"'\`]+" <<< "$code")
  ((by_commit)) || add_error "$INSTALLER: fetches nothing by NUC_COMMIT [nuc/fetch:none]"

  # 3. The installer's check before its run: the first line that runs install-nuc.sh, and the
  # lines that check it against INSTALLER_SHA256.
  # A run is a line that names install-nuc.sh, read without its URLs and the files it writes
  # by -o, --output, or '>', as the fetch does, or that pipes, so that no form of a shell, by its
  # path, after sudo, or sourced, goes unseen. A harmless pipe before the check fails too: the
  # check errs on the side of failing. Of the check's own line, the part before sha256sum is
  # read so.
  runs='install-nuc\.sh|(^|[^|])\|([^|]|$)'
  # shellcheck disable=SC2016 # the pattern matches a literal '$'
  checks='sha256sum[[:space:]]+([^;&|]*[[:space:]])?(--check|-c)([[:space:]][^;&|]*)?\$(INSTALLER_SHA256|\{INSTALLER_SHA256\})'
  # A check whose failure '||', '!', a condition, or a background '&' lets through checks nothing.
  lets='(^|[^A-Za-z0-9_])(if|while|until)[[:space:]]|(^|[;&|({[:space:]])![[:space:]]|(^|[^&>])&([^&>]|$)'
  # runs_in <text> — whether the text runs the installer, its URLs and written files aside.
  runs_in() {
    local t
    t="$(sed -E 's#[A-Za-z][A-Za-z0-9+.-]*://[^[:space:]"'"'"'`]+##g; s#(-o|--output)[[:space:]]+[^[:space:]]+##g; s#>[[:space:]]*[^[:space:]&]+##g' <<< "$1")"
    [[ "$t" =~ $runs ]]
  }
  run_at="" run_line="" check_at=""
  while IFS=$'\t' read -r at text; do
    [[ -n "$at" ]] || continue
    if [[ "$text" =~ $checks ]]; then
      if [[ -z "$run_at" ]] && runs_in "${text%%sha256sum*}"; then run_at="$at" run_line="$text"; fi
      [[ -z "$check_at" && "$text" != *'||'* && ! "$text" =~ $lets ]] && check_at="$at"
      continue
    fi
    if [[ -z "$run_at" ]] && runs_in "$text"; then run_at="$at" run_line="$text"; fi
  done <<< "$lines"
  if [[ -z "$run_at" ]]; then
    add_error "$INSTALLER: no line runs install-nuc.sh [nuc/run:none]"
  else
    [[ "$run_line" == *SHA256SUMS* ]] \
      || add_error "$INSTALLER:$run_at: runs the installer without $SUMS — the binary is installed only where it matches the release's checksums [nuc/sums:unused]"
  fi
  if [[ -z "$check_at" ]]; then
    add_error "$INSTALLER: runs no 'sha256sum --check' of INSTALLER_SHA256 — nothing runs before the installer matches it [nuc/check:none]"
  elif [[ -n "$run_at" ]] && ((check_at >= run_at)); then
    add_error "$INSTALLER:$check_at: checks the installer no earlier than line $run_at runs it [nuc/check:late]"
  fi
fi

if ((${#errors[@]})); then
  echo "nuc installer check FAILED:" >&2
  printf '  - %s\n' "${errors[@]}"
  exit 1
fi
echo "nuc installer check passed: $INSTALLER pins the release, its commit, and its SHA-256, and $SUMS stands beside it."
