#!/usr/bin/env bash
# Commitizen calls this after bumping the manifests and before committing.
set -euo pipefail

cargo update --workspace
for fixture in qtty/tests/fixtures/*/Cargo.lock; do
    cargo update --workspace --manifest-path "${fixture%/*}/Cargo.toml"
    git add -- "$fixture"
done
git add -- Cargo.toml Cargo.lock
