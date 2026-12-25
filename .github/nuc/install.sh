#!/usr/bin/env bash
#
# Installs the one nuc release that CI's jobs which run a git hook use (NUC-hooks-run-nuc §4).
# The workflows pin every action by commit SHA (SEC-actions-sha-checked-by-adapter), and a tool that
# moves the pin of the Action hivevm/nuc-tools moves it to a release's source commit, which installs
# nothing. So CI runs the installer of the release instead, as NUC-hooks-run-nuc's latitude says,
# and this file is the one place that names it: the version, the release commit of nuc-tools that
# carries the installer, and the installer's SHA-256. SHA256SUMS beside it is the release's own
# list, committed unchanged. Dependabot moves neither: a bump changes the version, the commit, the
# installer's SHA-256 here, and SHA256SUMS together, and nothing else.
#
# It fetches release/install-nuc.sh from that commit, never by a tag, and checks it against its
# SHA-256 before it runs it. The installer then fetches the binary of this machine from the
# release and installs it only where it matches SHA256SUMS.
#
# Usage:
#     .github/nuc/install.sh <directory>
# Exit code 0 when nuc is installed into the directory, 1 on a failed download or a checksum that
# does not match, 2 on a wrong call.

set -euo pipefail

NUC_VERSION="0.11.0"
# The release commit of nuc-tools v0.11.0, which the tag pinned/v0.11.0 names, and the SHA-256 of
# release/install-nuc.sh there.
NUC_COMMIT="fa4cc2f81efe2ab1e388872ca776531513072391"
INSTALLER_SHA256="99ce388f38a6f19b6c791b48e349f9d7034481fcef3fa9961b0c22bf59f96b76"

if (($# != 1)); then
  echo "Usage: .github/nuc/install.sh <directory>" >&2
  exit 2
fi
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
mkdir -p "$1"
target="$(cd "$1" && pwd)"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

curl --proto '=https' --tlsv1.2 --fail --silent --show-error --location --retry 3 \
  --output "$work/install-nuc.sh" \
  "https://raw.githubusercontent.com/hivevm/nuc-tools/$NUC_COMMIT/release/install-nuc.sh"
# Nothing runs before the installer matches its SHA-256.
(cd "$work" && sha256sum --check --strict <<< "$INSTALLER_SHA256  install-nuc.sh")
echo "$NUC_VERSION" > "$work/VERSION"
sh "$work/install-nuc.sh" "$here/SHA256SUMS" "$work/VERSION" "$target"

"$target/nuc" --version
