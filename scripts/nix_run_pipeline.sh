#!/usr/bin/env bash

set -eu

SCRIPT_PATH="$(realpath "$0")"
SCRIPTS_DIR="$(dirname "$SCRIPT_PATH")"

# Set up nix environment with all necessary tools and dependencies
# to run the pipeline.sh script
nix develop --command bash -c "$SCRIPTS_DIR/pipeline.sh"
