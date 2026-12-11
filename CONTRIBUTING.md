# Contributing

Use [Conventional Commits 1.0.0](https://www.conventionalcommits.org/en/v1.0.0/) in English, with optional scopes and breaking-change markers. Preserve the PR title and meaningful body when squash merging changes for a future release.

Install `uv tool install commitizen==4.20.1` and use `cz commit` locally. CI validates PR titles.

## Prepare a release locally

Start on a clean, up-to-date release checkout containing the previous release tag. Use Commitizen to select the version and generate the changelog. Before 1.0, a breaking change increments the minor version.

```sh
git fetch origin --tags
cz bump --dry-run --check-consistency
cz bump --yes --check-consistency
```

Commitizen reads `[workspace.package].version` from the root `Cargo.toml`, bumps the workspace's internal dependency constraints, prepends the new changelog entry, and creates the release commit and local tag. The pre-bump hook runs `cargo update --workspace` for the workspace and each fixture with a tracked lockfile. It stages the lockfiles and root manifest before Commitizen creates the commit. The downstream PyO3 smoke test resolves independently with an untracked lockfile.

Review the release commit and validate it with a current stable Rust toolchain. The Cargo publish dry run needs Cargo 1.90 or later for workspace packaging.

```sh
git show --stat HEAD
cargo fmt --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace --all-targets
cargo test --locked --workspace --doc
cargo publish --dry-run -p qtty-derive -p qtty-core -p qtty
```

## Publish an approved release

Land the verified release commit on `main` through the repository's merge process. If using a release PR, use a merge that preserves the tagged Commitizen commit. Once it is on `main`, push the local release tag to start the crates.io workflow.

```sh
git fetch origin main
tag=$(cz version --project --tag)
git merge-base --is-ancestor "${tag}^{commit}" FETCH_HEAD &&
    git push origin "refs/tags/$tag"
```

The tag workflow publishes changed, publishable crates in dependency order. For an intentional C API or ABI release, follow the separate [FFI publication procedure](qtty-ffi/README.md#publishing-policy).
