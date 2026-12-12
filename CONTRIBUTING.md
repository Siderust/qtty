# Contributing to Qtty

Use English [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/) for commits and PR titles. If you squash merge a change, preserve its conventional title and any breaking-change footer.

Initialize the pinned tooling after cloning.

```sh
git submodule sync --recursive
git submodule update --init --recursive
```

Follow the [Siderust DevOps release guide](https://github.com/Siderust/DevOps/blob/8bed0f8f7d0d77ee7ace47139f09e1caccfb4e56/README.md#local-development-and-releases) for installing Commitizen, preparing a release, and updating the submodule. The guide and installer are also in the pinned checkout at `.github/devops/README.md`. Qtty uses Rust and Cargo 1.99.0 for release preparation and leaves library compiler support to its Cargo manifests.

Qtty reads its release version from `[workspace.package]`. The local `.cz.toml` declares the versioned internal dependency requirements and passes the three tracked vector fixture manifests to the lockfile hook. The downstream PyO3 fixture resolves independently. Qtty's pre-1.0 breaking changes increment the minor version.

For a local publication dry run, start from the Commitizen-created tag on the local preparation branch, with that branch checked out. Run from the repository root.

```sh
RUSTUP_TOOLCHAIN=1.99.0 bash .github/devops/scripts/publish-cargo.sh \
  "$(cz version --project --tag)" "$(git symbolic-ref HEAD)" --package qtty-derive --package qtty-core --package qtty --dry-run
```

Keep the generated release commit at the tip of the release PR. After approval, use a merge that preserves that commit. The publication workflow accepts a matching version tag only when its commit is reachable from `main`. Configure the `crates-io` environment and its reviewer and deployment rules before using the workflow. The upload step uses `CARGO_REGISTRY_TOKEN`, which should be scoped to the automatic publication targets.

For a C API or ABI release, follow [Qtty's FFI publication policy](qtty-ffi/README.md#publishing-policy).
