#!/usr/bin/env bash
#
# Workflow permissions check: only the release job holds the write permission of the release
# (OPS-tags-release-library-and-engine clause 6).
#
# Clause 6 says that only the job that creates the release may hold `contents: write`, and that
# this job runs no build and no script of the repository. The check reads every workflow under
# .github/workflows/ and fails, naming the file, the line, and the job or the step, where:
#   - a workflow grants `contents: write`, or `write-all`, in its top-level `permissions`
#     [workflows/permissions:write];
#   - a job other than the job `release` of .github/workflows/release.yml grants `contents: write`,
#     or `write-all` [workflows/permissions:write];
#   - the job `release` of release.yml checks out the repository, uses a local action, or runs
#     bun, cargo, a package manager, a shell on a file, or a path of the repository
#     [workflows/permissions:step].
# It holds clause 6 and nothing beyond it: another write scope, or a workflow without
# `permissions`, is no finding here.
#
# It reads the workflows as their files are written: block YAML, top-level keys at column 0, jobs
# at two spaces, a job's keys at four, its steps at six and eight. A `permissions` value is
# `read-all`, `write-all`, `{}`, or a block of lines `<scope>: read|write|none`. Any other form,
# such as a flow mapping, an anchor, or an expression, fails and names the line, since the check
# could not tell what it grants [workflows/permissions:unread].
#
# Pure bash + awk. Usage:
#     .github/scripts/check-workflow-permissions.sh [--root <dir>]
# The root defaults to this repository; .github/scripts/test-check-workflow-permissions.sh passes
# fixtures.
# Exit code 0 when the check passes, 1 otherwise.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../../.agents/lib/bash.sh
source "$(dirname "${BASH_SOURCE[0]}")/../../.agents/lib/bash.sh"
# shellcheck source-path=SCRIPTDIR source=../../.agents/lib/root.sh
source "$(dirname "${BASH_SOURCE[0]}")/../../.agents/lib/root.sh"
usage=".github/scripts/check-workflow-permissions.sh [--root <dir>]"
enter_root "${BASH_SOURCE[0]}" "$usage" "$@"
set -- "${ARGS[@]}"
rest_args "${BASH_SOURCE[0]}" "$usage" 0 "$@"
DIR=".github/workflows"
RELEASE="$DIR/release.yml"

shopt -s nullglob
files=("$DIR"/*.yml "$DIR"/*.yaml)
if ((${#files[@]} == 0)); then
  echo "Workflow permissions check passed: no workflow under $DIR, so none holds a write permission. [workflows/permissions:passed]"
  exit 0
fi

# The findings of one workflow, one per line, each ending in its key.
read_workflow() {
  awk -v file="$1" -v release="$2" '
    function trim(s) { sub(/^[ \t]+/, "", s); sub(/[ \t]+$/, "", s); return s }
    function nocomment(s) { sub(/[ \t]+#.*$/, "", s); return trim(s) }
    function where() { return (job == "" ? "the workflow" : "job '\''" job "'\''") }
    function find(msg, key) {
      printf "%s:%d: %s (OPS-tags-release-library-and-engine clause 6) [workflows/permissions:%s]\n", \
        file, NR, msg, key
    }
    function unread(text) {
      find("cannot read the permissions of " where() " in '\''" text "'\'' as read-all, write-all, {}, or lines <scope>: read|write|none", "unread")
    }
    function grants(what) {
      if (job == "") {
        find("the workflow grants " what " to all its jobs at its top; only the release job may hold it", "write")
      } else if (!(release && job == "release")) {
        find("job '\''" job "'\'' grants " what "; only the job release of release.yml may hold it", "write")
      }
    }
    # A permissions value on the line of its key.
    function inline(v) {
      if (v == "") { inperm = 1; return }
      if (v == "read-all" || v == "{}") return
      if (v == "write-all") { grants("write-all"); return }
      unread(v)
    }
    # One line of a block of permissions.
    function entry(v) {
      if (v !~ /^[a-z-]+:[ \t]*(read|write|none)$/) { unread(v); return }
      if (v ~ /^contents:[ \t]*write$/) grants("contents: write")
    }
    # A step of the release job, by what it uses or runs.
    function step(key, v) {
      if (!(release && job == "release")) return
      if (key == "uses" && (v ~ /^actions\/checkout@/ || v ~ /^\.\.?\//)) {
        find("step " stepno " of job '\''release'\'' uses " v "; the job that creates the release runs nothing of the repository", "step")
      }
      if (key == "run" && v ~ /(^|[^A-Za-z0-9_.\/-])(bun|bunx|cargo|npm|npx|node|make|bash|sh|source)([^A-Za-z0-9_-]|$)|(^|[ \t;&|(])\.?\.?\/|(^|[ \t;&|(])(scripts|packages|crates|examples|\.github)\//) {
        find("step " stepno " of job '\''release'\'' runs '\''" v "'\''; the job that creates the release runs no build and no script of the repository", "step")
      }
    }
    /^[ \t]*#/ || /^[ \t]*$/ { next }
    {
      match($0, /^ */); indent = RLENGTH
      if (inrun && indent > runindent) { step("run", trim($0)); next }
      inrun = 0
      if (inperm && indent > permindent) { entry(nocomment($0)); next }
      inperm = 0
    }
    indent == 0 {
      top = $0; sub(/:.*/, "", top); job = ""; jobkey = ""
      if (top == "permissions") { permindent = 0; v = $0; sub(/^permissions:/, "", v); inline(nocomment(v)) }
      next
    }
    top == "jobs" && indent == 2 && /^  [A-Za-z0-9_-]+:[ \t]*$/ {
      job = trim($0); sub(/:.*/, "", job); jobkey = ""; stepno = 0; next
    }
    top == "jobs" && job != "" && indent == 4 {
      jobkey = trim($0); sub(/:.*/, "", jobkey)
      if (jobkey == "permissions") { permindent = 4; v = $0; sub(/^ *permissions:/, "", v); inline(nocomment(v)) }
      next
    }
    top == "jobs" && jobkey == "steps" && indent == 6 && /^      - / {
      stepno++; line = $0; sub(/^      - /, "        ", line)
    }
    top == "jobs" && jobkey == "steps" && indent >= 6 {
      line = (indent == 6 ? line : $0)
      if (line ~ /^        (uses|run):/) {
        key = trim(line); sub(/:.*/, "", key)
        v = line; sub(/^ *(uses|run):/, "", v); v = trim(v)
        if (key == "uses") v = nocomment(v)
        if (key == "run" && v ~ /^[|>][-+]?$/) { inrun = 1; runindent = 8; next }
        step(key, v)
      }
      next
    }
  ' "$1"
}

findings=()
for f in "${files[@]}"; do
  is_release=0
  [[ "$f" == "$RELEASE" ]] && is_release=1
  while IFS= read -r line; do
    [[ -n "$line" ]] && findings+=("$line")
  done < <(read_workflow "$f" "$is_release")
done

if ((${#findings[@]})); then
  echo "Workflow permissions check: ${#findings[@]} finding(s):" >&2
  printf '  %s\n' "${findings[@]}" >&2
  exit 1
fi
echo "Workflow permissions check passed (${#files[@]} workflows; only the job release of release.yml holds contents: write, and it runs nothing of the repository). [workflows/permissions:passed]"
