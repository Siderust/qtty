# Contributing to Qtty

Use English [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/) for commits and PR titles. If you squash merge a change, preserve its conventional title and any breaking-change footer.

Initialize the pinned tooling after cloning.

```sh
git submodule sync --recursive
git submodule update --init --recursive
```

Follow the [Siderust DevOps release guide](https://github.com/Siderust/DevOps/blob/24bc902f75265369044bc941ca920a2426b49a4c/README.md#local-development-and-releases) for installing Commitizen, preparing a release, and updating the submodule. The guide and installer are also in the pinned checkout at `.github/devops/README.md`. Qtty uses Rust and Cargo 1.99.0 for release preparation and leaves library compiler support to its Cargo manifests.

Qtty reads its release version from `[workspace.package]`. The local `.cz.toml` declares the versioned internal dependency requirements and passes the three tracked vector fixture manifests to the lockfile hook. The downstream PyO3 fixture resolves independently. Qtty's pre-1.0 breaking changes increment the minor version.

For a local publication dry run, start from the Commitizen-created tag on the local preparation branch, with that branch checked out. Run from the repository root.

```sh
RUSTUP_TOOLCHAIN=1.99.0 bash .github/devops/scripts/publish-cargo.sh \
  "$(cz version --project --tag)" "$(git symbolic-ref HEAD)" --package qtty-derive --package qtty-core --package qtty --dry-run
```

Keep the generated release commit at the tip of the release PR. After approval, use a merge that preserves that commit. The publication workflow accepts a matching version tag only when its commit is reachable from `main`.
## Publication approvals

Before using the workflow, configure the `crates-io` GitHub environment with required reviewers, prevention of self-review, and deployment rules allowing release tags matching `v[0-9]*` and the protected `main` branch for recovery. Disable administrator bypass where available. Store `QTTY_CRATES_IO_TOKEN` only in this environment and scope it to `qtty-derive`, `qtty-core`, and `qtty`. Protect `main` with review and CI requirements. Restrict creation of version tags to release maintainers and disallow their update or deletion.

## Recover a partial publication

Inspect the failed run and verify which exact crate versions exist on crates.io. Wait for successful uploads to appear in the registry index. An authorized maintainer can then open **Publish to crates.io** in Actions, choose **Run workflow** from `main`, and enter the original tag, the full commit SHA shown in the failed run’s authorization step, and only the still-missing package names separated by spaces. The workflow reuses the original release commit, verifies the package selection in a credential-free job and applies the same environment approvals as the tag-triggered run. The upload job uses a separate runner and rechecks the verified commit and package selection.

The automatic and recovery paths are limited to the three Rust crates. If every intended version is already present, close the incident without another upload.

For a C API or ABI release, follow [Qtty's FFI publication policy](qtty-ffi/README.md#publishing-policy).

Merge the DevOps PR before this consumer PR, preserving the pinned DevOps commit in its target branch with a merge commit. The referenced revision must remain reachable from a durable remote ref.

## Mandatory governance

Use the [shared governance policy](https://github.com/Siderust/DevOps/blob/24bc902f75265369044bc941ca920a2426b49a4c/docs/governance.md). After initializing the submodule, install the pinned Commitizen and enable the local hooks with `bash .github/devops/scripts/install-hooks.sh`. The protected remote path validates the whole commit range. Use the PR template headings and describe real validation and breaking-change impact.

The workflow and gitlink must reference the same reviewed DevOps SHA. Keep `.github/governance.json` aligned with Qtty's authoritative workspace version and inherited crate versions. The existing release rehearsal continues to validate Cargo and fixture lockfiles. The coverage report remains in the job summary and HTML artifact. PR validation runs with read-only permissions.

The [activation guide](https://github.com/Siderust/DevOps/blob/24bc902f75265369044bc941ca920a2426b49a4c/docs/governance-protection.md) lists the required Apps, reviewers and rulesets. Qtty #60 predates governance and must be bootstrapped separately as described there. After activation, integrate through the governed merge workflow rather than the standard merge buttons.
