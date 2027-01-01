#!/usr/bin/env bash
#
# Self-test of .github/scripts/check-workflow-permissions.sh.
# Verifies: OPS-tags-release-library-and-engine
#
# Each case builds a fixture under a temporary directory: workflows under .github/workflows/ in
# the shape of the repository's own, a release.yml with a read-only build job and a release job
# that alone holds contents: write, and a checks.yml. It applies the steps of the case, runs the
# check against the fixture, and asserts the exit code and the key with its subjects. The cases
# stand in .github/scripts/fixtures/check-workflow-permissions.txt, which says its format: the
# base tree passes, and each failing case breaks clause 6 of OPS-tags-release-library-and-engine
# or writes permissions in a form the check does not read. Three cases stay here: the base tree,
# the repository's own workflows, and a tree without workflows, which no step of the table writes.
#
# Usage:
#     .github/scripts/test-check-workflow-permissions.sh
# Exit code 0 when every case passes, 1 otherwise.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../../scripts/lib/selftest.sh
source "$(dirname "${BASH_SOURCE[0]}")/../../scripts/lib/selftest.sh"
CHECK="$ROOT/.github/scripts/check-workflow-permissions.sh"
TABLE="$ROOT/.github/scripts/fixtures/check-workflow-permissions.txt"

# The model of a tree: each workflow's jobs, its top-level permissions, and each job's permissions
# and steps, as the lines they are written in.
declare -A JOBS=() TOP=() PERM=() STEPS=() LINES=() RAW=()

base() {
  LINES=() RAW=()
  JOBS=([release.yml]="build release" [checks.yml]="checks")
  TOP=([release.yml]=$'permissions:\n  contents: read' [checks.yml]=$'permissions:\n  contents: read')
  PERM=([release.yml/build]="" [release.yml/release]=$'    permissions:\n      contents: write'
    [checks.yml/checks]="")
  STEPS=(
    [release.yml/build]=$'      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1\n        with:\n          persist-credentials: false\n      - name: Install dependencies\n        run: bun install --frozen-lockfile'
    [release.yml/release]=$'      - uses: actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333 # v8.0.2\n        with:\n          name: release\n      - name: Create the release from the tag\n        env:\n          GH_TOKEN: ${{ github.token }}\n        run: |\n          gh release create "$TAG" --verify-tag \\\n            release/assets/comb.js release/assets/SHA256SUMS'
    [checks.yml/checks]=$'      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1\n      - run: nuc gate --ci'
  )
}

# write <dir> — the workflows of the model under <dir>/.github/workflows/.
write() {
  local dir="$1" file job
  mkdir -p "$dir/.github/workflows"
  for file in "${!RAW[@]}"; do printf '%s\n' "${RAW[$file]}" > "$dir/.github/workflows/$file"; done
  for file in "${!JOBS[@]}"; do
    [[ -z "${RAW[$file]:-}" ]] || continue
    {
      echo "name: ${file%.*}"
      echo "# A comment at the top."
      echo "on:"
      echo "  push:"
      echo "    tags: [\"v*.*.*\"]"
      [[ -z "${TOP[$file]:-}" ]] || printf '%s\n' "${TOP[$file]}"
      echo "jobs:"
      for job in ${JOBS[$file]}; do
        echo "  $job:"
        echo "    runs-on: ubuntu-latest"
        [[ -z "${LINES[$file/$job]:-}" ]] || printf '%s\n' "${LINES[$file/$job]}"
        [[ -z "${PERM[$file/$job]:-}" ]] || printf '%s\n' "${PERM[$file/$job]}"
        echo "    steps:"
        printf '%s\n' "${STEPS[$file/$job]}"
      done
    } > "$dir/.github/workflows/$file"
  done
}

# --- cases read from the fixture table ----------------------------------------------------

n=0
while IFS= read -r line; do
  table_row "$line" "^(pass|fail) \\| " || continue
  n=$((n + 1))
  IFS=$'\x1f' read -r want needle name tree <<< "${line// | /$'\x1f'}"
  d="$work/table-$n"
  base
  [[ "$tree" != - ]] || tree=""
  while IFS= read -r s; do
    [[ -n "$s" ]] || continue
    read -r op file rest <<< "$s"
    case "$op" in
      top)
        [[ "$rest" == - ]] && rest=""
        TOP[$file]="$(printf '%b' "$rest")" ;;
      perm)
        read -r job text <<< "$rest"
        text="${s#* "$file" "$job" }"
        [[ "$text" == - ]] && text=""
        PERM[$file/$job]="$(printf '%b' "$text")" ;;
      step)
        read -r job _ <<< "$rest"
        text="${s#* "$file" "$job" }"
        STEPS[$file/$job]+=$'\n'"$(printf '%b' "$text")" ;;
      jobline)
        read -r job _ <<< "$rest"
        text="${s#* "$file" "$job" }"
        LINES[$file/$job]+="${LINES[$file/$job]:+$'\n'}$(printf '%b' "$text")" ;;
      raw)
        RAW[$file]="$(printf '%b' "$rest")" ;;
      file)
        JOBS[$file]="$rest" TOP[$file]=""
        PERM[$file/$rest]="" STEPS[$file/$rest]="      - run: echo hi" ;;
      *) echo "fixture table: unknown step '$op'" >&2; exit 1 ;;
    esac
  done <<< "${tree//; /$'\n'}"
  write "$d"
  out="$(bash "$CHECK" --root "$d" 2>&1)"
  table_case "$name" "$want" "$needle" "$?" "$out"
done < "$TABLE"
((n > 0)) || { echo "FAIL: no case read from $TABLE" >&2; failed=$((failed + 1)); }

# --- cases no row can show -----------------------------------------------------------------

# The base tree passes, the one every row starts from.
base
write "$work/base"
out="$(bash "$CHECK" --root "$work/base" 2>&1)"
table_case "the base tree" pass "workflows/permissions:passed" "$?" "$out"

# The repository's own workflows pass, as they stand.
out="$(bash "$CHECK" --root "$ROOT" 2>&1)"
table_case "the repository's own workflows" pass "workflows/permissions:passed" "$?" "$out"

# A tree without workflows grants nothing: the check passes and says so.
mkdir -p "$work/none"
out="$(bash "$CHECK" --root "$work/none" 2>&1)"
table_case "a tree without workflows" pass "workflows/permissions:passed" "$?" "$out"

# --- summary -------------------------------------------------------------------------------

summary "Workflow permissions self-test"
