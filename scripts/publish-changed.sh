#!/usr/bin/env bash
# Publish changed, publishable workspace packages in Cargo's dependency order.
# Set PUBLISH_BASE_TAG to override the previous reachable release tag.
set -euo pipefail

confirm_ffi=false
dry_run=false
for arg in "$@"; do
    case "$arg" in
        --confirm-ffi) confirm_ffi=true ;;
        --dry-run) dry_run=true ;;
        *) echo "Usage: $0 [--confirm-ffi] [--dry-run]" >&2; exit 1 ;;
    esac
done

cd "$(git rev-parse --show-toplevel)"
base_ref=HEAD
if git describe --exact-match --tags --match 'v[0-9]*' HEAD >/dev/null 2>&1; then
    base_ref=HEAD^
fi
base_tag=${PUBLISH_BASE_TAG:-$(git describe --tags --abbrev=0 --match 'v[0-9]*' "$base_ref" 2>/dev/null || git rev-list --max-parents=0 HEAD)}
echo "Diffing against base: $base_tag"

changed=$(git diff --name-only "$base_tag" HEAD)
if [[ -z "$changed" ]]; then
    echo "No changed files since $base_tag. Nothing to publish."
    exit 0
fi

# Cargo will order the selected packages and wait for their registry entries.
publishable=$(cargo metadata --no-deps --format-version 1 |
    jq -r '.packages[] | select(.publish != []) | [.name, .manifest_path] | @tsv')
packages=()
while IFS=$'\t' read -r name manifest; do
    [[ -n "$name" ]] || continue
    package_dir=$(dirname "${manifest#"$PWD/"}")
    if git diff --quiet "$base_tag" HEAD -- Cargo.toml "$package_dir"; then
        continue
    fi

    if [[ "$name" == *-ffi || "$package_dir" == ffi || "$package_dir" == */ffi ]]; then
        if ! "$confirm_ffi"; then
            echo "ERROR: $name is an FFI crate. Pass --confirm-ffi to allow publishing FFI crates." >&2
            exit 2
        fi
        if grep -rq 'TODO: justify soundness' "$package_dir/src"; then
            echo "ERROR: $name has unsafe blocks without a soundness rationale." >&2
            exit 1
        fi
    fi
    packages+=(-p "$name")
done <<< "$publishable"

if (( ${#packages[@]} == 0 )); then
    echo "No changed, publishable packages."
    exit 0
fi

if "$dry_run"; then
    printf 'DRY-RUN: cargo publish --no-verify'
    printf ' %q' "${packages[@]}"
    printf '\n'
else
    cargo publish --no-verify "${packages[@]}"
fi
