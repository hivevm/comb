#!/usr/bin/env bash
#
# Action references check: every action of every workflow is referenced by its full commit SHA
# (SEC-actions-sha-checked-by-adapter). It runs the sensor beside it, sensor-action-refs.sh, with
# '--require sha', which fails on any other form; the runner runs the sensor itself without the
# flag, as a report. test-sensor-action-refs.sh holds the flag's cases.
#
# Verifies: SEC-actions-sha-checked-by-adapter
#
# Usage:
#     scripts/host/github/check-action-refs.sh [--root <dir>]
# Exit code 0 when every reference is a commit SHA, 1 otherwise, 2 on a wrong call.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../../lib/bash.sh
source "$(dirname "${BASH_SOURCE[0]}")/../../lib/bash.sh"
# shellcheck source-path=SCRIPTDIR source=../../lib/root.sh
source "$(dirname "${BASH_SOURCE[0]}")/../../lib/root.sh"
usage="scripts/host/github/check-action-refs.sh [--root <dir>]"
enter_root "${BASH_SOURCE[0]}" "$usage" "$@"
rest_args "${BASH_SOURCE[0]}" "$usage" 0 "${ARGS[@]}"

exec bash "$(dirname "${BASH_SOURCE[0]}")/sensor-action-refs.sh" --root "$ROOT" --require sha
