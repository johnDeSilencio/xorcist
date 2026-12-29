#!/usr/bin/env bash

set -eu

SCRIPT_PATH="$(realpath "$0")"
SCRIPTS_DIR="$(dirname "$SCRIPT_PATH")"

# Navigate to the root of the repository
cd "$SCRIPTS_DIR/../"

just build
just build-release
just reproducible-build
just format-check
just docs
just lint
just test
just audit
just audit-release
just broken-links
just sbom
