#!/usr/bin/env bash
#
# Action references check: every action of every workflow is referenced by its full commit SHA
# (SEC-actions-sha-checked-in-github). It runs nuc's sensor 'nuc sense action-refs' with
# '--require sha', which fails on any other form; nuc gate runs the sensor itself without the
# flag, as a report, and nuc's tests hold the flag's cases. A [[check]] of nuc.toml runs this one.
#
# Verifies: SEC-actions-sha-checked-in-github
#
# Usage:
#     .github/scripts/check-action-refs.sh [--root <dir>]
# Exit code 0 when every reference is a commit SHA, 1 otherwise, 2 on a wrong call.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../../.agents/lib/bash.sh
source "$(dirname "${BASH_SOURCE[0]}")/../../.agents/lib/bash.sh"
# shellcheck source-path=SCRIPTDIR source=../../.agents/lib/root.sh
source "$(dirname "${BASH_SOURCE[0]}")/../../.agents/lib/root.sh"
usage=".github/scripts/check-action-refs.sh [--root <dir>]"
enter_root "${BASH_SOURCE[0]}" "$usage" "$@"
rest_args "${BASH_SOURCE[0]}" "$usage" 0 "${ARGS[@]}"

exec nuc sense action-refs --repo "$ROOT" --require sha
