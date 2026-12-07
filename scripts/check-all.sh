#!/usr/bin/env bash
#
# Runs every consistency check this repository enforces, in one command.
#
# AGENTS.md §5 requires these checks to pass before pushing. This script is the local equivalent
# of .github/workflows/checks.yml; the rule docs/check-lists of check-docs.sh holds the two lists,
# the required status checks named in CONTRIBUTING.md, and the scripts under scripts/ together. A
# script that runs on a human's instruction only is named on an '# On instruction:' line below,
# and a workflow that publishes rather than checks, such as a release, on a '# Not a gate:' line.
#
# Every check runs even after an earlier one fails, so a single run reports everything that is
# wrong instead of the first thing. The exit code is what a pre-push decision is made on.
#
# A check or self-test that passes shows its last line, its summary, and any line that says it
# skipped something, such as the shell lint without ShellCheck; so does a sensor run with
# --require, which is a check (NUC-checks-are-bash §4). A sensor shows its first line, the
# headline that says what it found, and how many more lines its report has, blank ones not
# counted. One that fails shows all it printed. A session reads every line a run prints, so a
# green run costs a line a check. With --verbose every check and sensor shows all it printed; the
# reviewer is handed that output. Each label is followed by the whole seconds the check ran, and
# the run names the slowest and its own time before its result, so a slow check or a slow
# platform shows in every local run; CI runs each script as a step of its own and shows the
# step's time. A check skipped in changed mode shows no time.
#
# With --changed, a self-test (scripts/test-*.sh) runs only where the branch changed what it
# tests: the self-test itself or a path its '# Inputs:' header line names, changed in the working
# tree against the merge base with origin/main, else main, untracked files included. A path in
# that line is a file, or with a trailing '/' a directory. The line goes on in the comment lines
# right after it that start with '#' and three spaces or more, so that it holds the width of a
# comment. A self-test without the line or naming a path that does not exist runs, and so does
# everything on main or without such a merge base. The checks, the sensors, and a project's build,
# test, and lint always run. The hooks run this mode before a push and on the conclusion of a
# conflicted merge; CI runs every self-test, so what is skipped here is still decided before
# anything reaches main.
#
# Pure bash + coreutils/git. The individual checks state their own dependencies — the shell lint
# needs ShellCheck and skips itself with a notice where it is missing.
#
# Usage:
#     scripts/check-all.sh [--changed] [--verbose]   (or: bash scripts/check-all.sh …)
# CHECK_ALL_JOBS=<n> runs at most n checks at once, 1 one after another; the default is the
# number of processors.
# One run holds a lock while it runs, and another waits for it; CHECK_ALL_LOCK=<dir> names the
# lock, by default /tmp/check-all-<uid>.lock: one path for every session of the user, whatever
# its environment.
# Exit code 0 when every check passes, 1 when any of them fails, 2 on an unknown argument or a
# CHECK_ALL_JOBS that is no number from 1 up.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=lib/bash.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/bash.sh"
# shellcheck source-path=SCRIPTDIR source=lib/git.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/git.sh"

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

changed_mode=0
verbose=0
for arg in "$@"; do
  case "$arg" in
    --changed) changed_mode=1 ;;
    --verbose) verbose=1 ;;
    *) echo "check-all: unknown argument '$arg' — usage: scripts/check-all.sh [--changed] [--verbose]" >&2; exit 2 ;;
  esac
done

# The paths changed against the merge base with origin/main, else main, read once: the local
# main may lag the remote's, or a clone without the hooks may have moved it. On main, or without
# a merge base, changed mode is off and everything runs.
changed=()
if ((changed_mode)); then
  branch="$(git -C "$ROOT" symbolic-ref --short -q HEAD 2>/dev/null || true)"
  base="$(cd "$ROOT" && main_merge_base HEAD)"
  if [[ "$branch" == "main" || -z "$base" ]]; then
    changed_mode=0
  else
    # NUL-separated: on lines, git quotes a path with a special character, which then matches no
    # input.
    mapfile -d '' -t changed < <(
      git -C "$ROOT" diff -z --name-only --no-renames "$base" --
      git -C "$ROOT" ls-files -z --others --exclude-standard
    )
  fi
fi

# needs_run <script> — whether a script runs in changed mode: it is no self-test, it names no
# inputs, on its Inputs line and the lines that go on from it, or one that does not exist, or a
# changed path is the self-test or one of its inputs.
needs_run() {
  local script="$1" line path c
  local -a inputs
  [[ "$script" == scripts/test-*.sh ]] || return 0
  line="$(awk '/^# Inputs:/ && !seen { seen = 1; print substr($0, 10); next }
    seen && /^#   +[^ ]/ { print substr($0, 2); next } seen { exit }' "$ROOT/$script")"
  [[ -n "$line" ]] || return 0
  read -r -d '' -a inputs <<< "$line"
  ((${#inputs[@]})) || return 0
  for path in "${inputs[@]}"; do
    [[ -e "$ROOT/$path" ]] || return 0
  done
  for c in "${changed[@]}"; do
    [[ "$c" == "$script" ]] && return 0
    for path in "${inputs[@]}"; do
      if [[ "$path" == */ ]]; then
        [[ "$c" == "$path"* ]] && return 0
      else
        [[ "$c" == "$path" ]] && return 0
      fi
    done
  done
  return 1
}

# The checks run side by side, as many at once as the machine has processors, or as
# CHECK_ALL_JOBS says; 1 runs them one after another. Each writes to a file of its own, and the
# files are printed in the order of the list below once all have finished, so the output reads as
# a run one after another would. A check therefore depends on no other and writes nowhere another
# reads: the self-tests build their fixtures in a directory of their own, and a run line added
# for a project's build keeps to the same. A runner stopped by a signal stops the checks it
# started and waits for them; what a check started in turn may outlive it.
max_jobs="${CHECK_ALL_JOBS:-$(nproc 2>/dev/null || getconf _NPROCESSORS_ONLN 2>/dev/null || echo 4)}"
if [[ ! "$max_jobs" =~ ^[1-9][0-9]*$ ]]; then
  echo "check-all: CHECK_ALL_JOBS is '$max_jobs', not a number of checks from 1 up" >&2
  exit 2
fi
out="$(mktemp -d)"
labels=() kinds=() running=0
lock_held=0
# stop — on every exit, a signal's included: stop the check of every job the runner still has, the
# one started an instant before included, wait for them, and remove their files. It sends the
# TERM to the check itself, never to the job's subshell, which traps nothing: a trap there is
# inherited by the check's process until its exec, and a TERM that reaches it in between is lost
# on the exec. Untrapped, a TERM before the exec ends that process before the check starts, and
# one after it reaches the check. The check's id is known once the subshell has written it, so
# stop() waits for it, or for the subshell to have ended.
# shellcheck disable=SC2317 # run by the trap
stop() {
  local job
  for job in $(jobs -p); do
    until [[ -e "$out/check.$job" ]] || ! kill -0 "$job" 2>/dev/null; do sleep 0.01; done
    [[ -e "$out/check.$job" ]] && kill "$(cat "$out/check.$job" 2>/dev/null)" 2>/dev/null
  done
  wait
  rm -rf "$out"
  if ((lock_held)); then rm -rf "$lock"; fi
}
trap stop EXIT

# One run at a time per user and machine: a second run, such as a reviewer's beside an
# implementer's in another worktree, waits for the lock and says so, since two at once overload the
# machine until timed tests fail. The lock is a directory, which mkdir creates or refuses at once,
# on macOS too; it holds the process id of its run. A lock whose run has ended, killed before it
# removed it, is taken over. A run started beneath the run that holds it, such as a copy a
# self-test starts, inherits CHECK_ALL_LOCK_HOLDER and takes no lock.
lock="${CHECK_ALL_LOCK:-/tmp/check-all-$(id -u).lock}"
lock_said=0
if [[ -z "${CHECK_ALL_LOCK_HOLDER:-}" ]]; then
  until mkdir "$lock" 2>/dev/null; do
    holder="$(cat "$lock/pid" 2>/dev/null)"
    if [[ "$holder" =~ ^[0-9]+$ ]] && ! kill -0 "$holder" 2>/dev/null; then
      echo "check-all: takes over the lock $lock of run $holder, which has ended" >&2
      rm -rf "$lock"
      continue
    fi
    if ((!lock_said)); then
      echo "check-all: waits for run ${holder:-?} to end, which holds the lock $lock" >&2
      lock_said=1
    fi
    sleep 1
  done
  lock_held=1
  echo "$$" > "$lock/pid"
  export CHECK_ALL_LOCK_HOLDER="$$"
fi

# run <label> <script> [args...] — start one check, its output and exit code kept under $out. The
# subshell writes the check's id to check.<its own id> for stop(), at once by a rename, and
# removes it once the check has ended. Its last writes may find $out removed by stop(); what they
# would print then is dropped, and nothing else the subshell prints, such as a failed fork.
run() {
  local label="$1" script="$2" i="${#labels[@]}"
  shift 2
  labels+=("$label")
  kinds+=("$([[ "$script" == scripts/sensor-*.sh && " $* " != *" --require "* ]] && echo sensor || echo check)")
  if ((changed_mode)) && ! needs_run "$script"; then
    echo "skipped — neither it nor its inputs changed against main; CI runs it" > "$out/$i"
    echo 0 > "$out/$i.rc"
    return
  fi
  while ((running >= max_jobs)); do wait -n; running=$((running - 1)); done
  {
    start=$SECONDS
    bash "$ROOT/$script" "$@" > "$out/$i" 2>&1 &
    echo "$!" > "$out/new.$BASHPID" && mv "$out/new.$BASHPID" "$out/check.$BASHPID"
    wait "$!"
    rc=$?
    rm -f "$out/check.$BASHPID" 2>/dev/null
    echo "$rc" 2>/dev/null > "$out/$i.rc"
    echo $((SECONDS - start)) 2>/dev/null > "$out/$i.s"
  } &
  running=$((running + 1))
}

run "Documentation self-test" scripts/test-check-docs.sh
run "Documentation consistency" scripts/check-docs.sh
run "Normalize map self-test" scripts/test-normalize-remap.sh
# The readiness script rebases a branch on a human's instruction, as step 7 of
# Integration branches in CONTRIBUTING.md; its self-test runs here.
# On instruction: scripts/ready-for-main.sh
run "Readiness script self-test" scripts/test-ready-for-main.sh
# The drop script moves main and deletes a branch on a human's instruction, as step 8 of the
# Integration branches of CONTRIBUTING.md; its self-test runs here.
# On instruction: scripts/drop-merged-branch.sh
run "Drop script self-test" scripts/test-drop-merged-branch.sh
# The commit check checks out every commit of a branch and runs the checks on each, before a merge
# on a human's instruction, as step 2 of the Integration branches of CONTRIBUTING.md: a fourth
# kind beside the three of NUC-checks-are-bash §7 (DEV-commit-checks-on-instruction). Its
# self-test runs here.
# On instruction: scripts/check-commits.sh
run "Commit checks self-test" scripts/test-check-commits.sh
run "Plan modes self-test" scripts/test-check-plan-modes.sh
run "Plan modes" scripts/check-plan-modes.sh
run "Traceability self-test" scripts/test-check-traceability.sh
run "Traceability" scripts/check-traceability.sh
run "Citations self-test" scripts/test-check-citations.sh
run "Citations" scripts/check-citations.sh
run "Dev Container self-test" scripts/test-check-devcontainer.sh
run "Dev Container" scripts/check-devcontainer.sh
run "Tests-kept sensor self-test" scripts/test-sensor-tests-kept.sh
run "Tests-kept sensor" scripts/sensor-tests-kept.sh
run "Binding ADRs sensor self-test" scripts/test-sensor-binding-adrs.sh
run "Binding ADRs sensor" scripts/sensor-binding-adrs.sh
run "Plain rules sensor self-test" scripts/test-sensor-plain-rules.sh
run "Plain rules check" scripts/sensor-plain-rules.sh --require
run "Revision-due sensor self-test" scripts/test-sensor-revision-due.sh
run "Revision-due sensor" scripts/sensor-revision-due.sh
run "Plan frontier sensor self-test" scripts/test-sensor-plan-frontier.sh
run "Plan frontier sensor" scripts/sensor-plan-frontier.sh
run "Backlog sensor self-test" scripts/test-sensor-backlog.sh
run "Backlog sensor" scripts/sensor-backlog.sh
run "Action references sensor self-test" scripts/test-sensor-action-refs.sh
# Verifies: SEC-actions-pinned-by-sha — every action is referenced by its full commit SHA.
run "Action references by commit SHA" scripts/sensor-action-refs.sh --require sha
run "Review binding sensor self-test" scripts/test-sensor-review-binding.sh
run "Review binding sensor" scripts/sensor-review-binding.sh
run "Superseded citations sensor self-test" scripts/test-sensor-superseded-citations.sh
run "Superseded citations sensor" scripts/sensor-superseded-citations.sh
# The repository settings sensor reads GitHub and runs on a human's instruction
# (NUC-checks-are-bash §7); its self-test runs here.
# On instruction: scripts/sensor-repo-settings.sh
run "Repository settings sensor self-test" scripts/test-sensor-repo-settings.sh
# The work measures sensor reads the pull requests on GitHub and runs on a human's instruction
# (NUC-checks-are-bash §7); its self-test runs here.
# On instruction: scripts/sensor-work-measures.sh
run "Work measures sensor self-test" scripts/test-sensor-work-measures.sh
# The release notes sensor reads the pull requests on GitHub and runs on a human's instruction
# (NUC-checks-are-bash §7); its self-test runs here.
# On instruction: scripts/sensor-release-notes.sh
run "Release notes sensor self-test" scripts/test-sensor-release-notes.sh
# The red commits sensor runs the checks of every commit it reads and runs on a human's
# instruction for its cost (NUC-checks-are-bash §7); its self-test runs here.
# On instruction: scripts/sensor-red-commits.sh
run "Red commits sensor self-test" scripts/test-sensor-red-commits.sh
run "Check runner self-test" scripts/test-check-all.sh
run "Git hooks self-test" scripts/test-git-hooks.sh
run "Hooks pin self-test" scripts/test-check-hooks.sh
run "Hooks pin" scripts/check-hooks.sh
run "nuc installer self-test" scripts/test-check-nuc-install.sh
run "nuc installer" scripts/check-nuc-install.sh
run "Shell lint self-test" scripts/test-check-shell.sh
run "Shell lint" scripts/check-shell.sh
run "Structure self-test" scripts/test-check-structure.sh
run "Structure" scripts/check-structure.sh
run "Dependencies self-test" scripts/test-check-dependencies.sh
run "Dependencies" scripts/check-dependencies.sh
run "Container self-test" scripts/test-check-container.sh
run "Container" scripts/check-container.sh
run "Overview self-test" scripts/test-check-overview.sh
run "Overview" scripts/check-overview.sh
run "Comment width self-test" scripts/test-check-comment-width.sh
run "Comment width" scripts/check-comment-width.sh
run "Engine check self-test" scripts/test-check-engine.sh
run "Bundle check self-test" scripts/test-check-bundle.sh
# The comparison of surviving mutants reads the output of cargo-mutants, which the weekly
# Mutation testing workflow writes in about an hour; its self-test runs here.
# Not a gate: .github/workflows/mutation.yml
# On instruction: scripts/check-mutants.sh
run "Mutants check self-test" scripts/test-check-mutants.sh
# The build, the lint, and the tests, then the engine and bundle checks that read what the build
# wrote, one after another in this one line.
run "Build, test, lint" scripts/check-code.sh
# The weekly benchmark measures on a runner and compares with the baselines
# (DEV-bun-vite-wasm-pack); the Dev
# Container workflow builds the container, which needs a container engine the container lacks
# (SEC-no-container-engine).
# Not a gate: .github/workflows/benchmark.yml
# Not a gate: .github/workflows/devcontainer.yml

wait

failed=()
slowest="" slowest_s=-1
for i in "${!labels[@]}"; do
  # The seconds the check ran, after its label; a check skipped in changed mode did not run.
  secs="$(cat "$out/$i.s" 2>/dev/null)" took=""
  if [[ -n "$secs" ]]; then
    took=" ($secs s)"
    ((secs > slowest_s)) && slowest="${labels[i]}" slowest_s="$secs"
  fi
  if [[ "$(cat "$out/$i.rc" 2>/dev/null)" != 0 ]]; then
    failed+=("${labels[i]}")
  elif ((!verbose)) && [[ "${kinds[i]}" == check ]]; then
    last="$(grep -v '^[[:space:]]*$' "$out/$i" | tail -n 1)"
    printf 'ok: %s%s%s\n' "${labels[i]}" "$took" "${last:+ — $last}"
    grep -iE 'skip' "$out/$i" | grep -vxF -- "$last" | sed 's/^/    /'
    continue
  elif ((!verbose)); then
    first="$(grep -m1 -v '^[[:space:]]*$' "$out/$i")"
    more="$(grep -cv '^[[:space:]]*$' "$out/$i")"
    more=$((more - 1))
    printf 'sensor: %s%s%s%s\n' "${labels[i]}" "$took" "${first:+ — $first}" \
      "$( ((more > 0)) && echo " (+$more line$( ((more == 1)) || echo s); --verbose shows them)")"
    continue
  fi
  printf '\n==> %s%s\n' "${labels[i]}" "$took"
  cat "$out/$i"
done

printf '\n'
[[ -n "$slowest" ]] && echo "Slowest: $slowest, $slowest_s s; the run took $SECONDS s."
if ((${#failed[@]})); then
  echo "FAILED:" >&2
  printf '  - %s\n' "${failed[@]}" >&2
  exit 1
fi
echo "All checks passed."
