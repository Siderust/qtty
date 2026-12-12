#!/usr/bin/env bash
# Qtty's manually approved C API/ABI publication path.
set -euo pipefail

if (( $# < 2 || $# > 3 )) || [[ "$2" != --confirm-ffi || "${3:---dry-run}" != --dry-run ]]; then
    echo "Usage: $0 TAG --confirm-ffi [--dry-run]" >&2
    exit 2
fi
cd "$(git rev-parse --show-toplevel)"
git fetch origin refs/heads/main:refs/remotes/origin/main
publisher=.github/devops/scripts/publish-cargo.sh
branch=refs/remotes/origin/main

bash "$publisher" "$1" "$branch" --package qtty-ffi --check
if grep -rq 'TODO: justify soundness' qtty-ffi/src; then
    echo "Resolve the outstanding FFI soundness rationales before publication." >&2
    exit 1
else
    status=$?
    test "$status" -eq 1
fi
cargo test --locked -p qtty-ffi --all-features
cargo clippy --locked -p qtty-ffi -- -D warnings
bash "$publisher" "$1" "$branch" --package qtty-ffi "${@:3}"
