# Rust Consumer API

## Boundary

The `norm-spec` package is the public, filesystem-aware Rust facade. It owns:

- explicit root and target orchestration;
- root containment and `.norm` symbolic-link handling;
- packaged root and profile Schemas;
- packaged authoring templates;
- completed collect and validation response models;
- typed failures when an operation cannot complete.

`norm-spec-core` remains the deterministic semantic implementation. Consumers
normally depend on `norm-spec`; they do not copy core modules, Schema files, or
CLI adapters. `norm-spec-cli` uses the same facade and only adds arguments,
presentation, JSON serialization, and process exit codes.

## Dependency

Gate D validates exact-revision Git consumption before registry publication:

```toml
[dependencies]
norm-spec = { git = "https://github.com/CyanoOrg/norm-spec", rev = "<exact-commit>" }
```

Do not use a sibling `path = "../norm-spec"` dependency as integration
evidence. crates.io publication and its core → facade → CLI order are Gate E
checkpoints; the current package names are not a publication claim.

Pin the facade to an exact version once it resolves from crates.io. `0.2.0-rc.1`
is the release candidate (batch collect via `collect_batch`); `0.1.0` is stable.

```toml
[dependencies]
norm-spec = "=0.2.0-rc.1"
```

Do not switch from the Git revision merely because a package name or one
upstream crate is visible. The facade version itself must resolve, and the
consumer must compare the compatibility identities it requires.

## Collect

```rust
use std::path::Path;
use norm_spec::{CollectRequest, collect};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let response = collect(CollectRequest::new(
        Path::new("project"),
        Path::new("docs/module"),
    ))?;
    for convention in response.norms {
        println!("{}", convention.path);
    }
    Ok(())
}
```

A relative collect target is resolved from the explicit root. Results preserve
most-specific-first inheritance. Missing, outside-root, unreadable, malformed,
or symbolic-link convention inputs return `ApiError`; they never return an
empty successful ruleset.

### Batch collect

```rust
use std::path::Path;
use norm_spec::{CollectBatchRequest, collect_batch};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let response = collect_batch(CollectBatchRequest::new(
        Path::new("project"),
        [Path::new("docs/module"), Path::new("src")],
    ))?;
    for scope in &response.scopes {
        for entry in &scope.norms {
            if entry.is_reference() {
                continue; // an earlier scope rendered this file in full
            }
            println!("{} {}", scope.target, entry.path);
        }
    }
    Ok(())
}
```

`collect_batch` returns the `norm-spec/collect/v2` shape: scopes in request
order, entries most-specific-first, a `digest` on every entry, and reference
entries (`is_reference()`) for files an earlier scope rendered in full. Every
target is validated before any convention is read. A usage failure names no
target (`norm/usage/missing-argument`) or more than `COLLECT_V2_MAX_TARGETS`
(`norm/usage/target-limit`); the v1 failures apply to the root and every
target; and an operation failure `norm/collect/budget-exceeded` means the
batch exceeds `COLLECT_V2_SIZE_BUDGET_BYTES` of rendered content. Identical
requests produce identical responses. The addition is additive, so the Rust
API identifier stays `norm-spec/rust-api/v1`: discover batch support through
the handshake's `machineApis` entry `norm-spec/collect/v2`.

## Validate

```rust
use std::path::Path;
use norm_spec::{ValidateRequest, validate};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = Path::new("project");
    let one = validate(ValidateRequest::path(root, Path::new("docs/.norm")))?;
    let all = validate(ValidateRequest::all(root))?;
    assert_eq!(one.summary.files, 1);
    assert!(all.summary.files >= one.summary.files);
    Ok(())
}
```

Relative validation inputs and explicit Schema directories are resolved from
the validation root. Builders opt into legacy input, unknown-key compatibility,
an explicit profile, or an explicit Schema directory. Strict-warning policy is
not part of evaluation; callers decide whether completed warnings are fatal.

Validation diagnostics are successful `ValidateResponse` values, even when the
response contains errors. `ApiError` is reserved for failures that prevent
evaluation. `FailureClass::Usage` identifies invalid containment or Schema
configuration; `FailureClass::Operation` identifies unavailable paths, I/O,
or parsing failures. Neither classification embeds a process exit code.

## Release assets

`embedded_schema_bundle`, `schema_bundle_from_dir`, `profile_template`, and
`PROFILE_NAMES` expose the same release-owned assets used by the CLI. Explicit
Schema loading remains offline and fails if required resources are unavailable.

The permanent package gate runs:

```bash
bash scripts/check-packages.sh
```

It checks facade and runner package contents, verifies core, facade, and CLI
together via an isolated temporary workspace registry, and builds an unrelated
consumer from the exact current Git revision.

## Machine compatibility and conformance

Rust API availability does not imply CLI compatibility. An installed candidate
reports exact machine identity without help-text scraping:

```bash
norm compatibility --pretty
```

The `norm-spec/compatibility/v1` response names the accepted format, public
Rust surface, machine APIs, bundle/report protocols, the frozen primary suite
count and exact contract digest (`conformance`), and every shipped suite under
`conformanceSuites`. Consumers compare required identifiers directly; product
SemVer is identity data, not a protocol substitute.

The CLI package also installs an independent runner:

```bash
norm-spec-conformance \
  --candidate /exact/path/to/norm \
  --contract-dir /exact/path/to/exported-bundle \
  --suite norm-spec/a1-cli/v1 \
  --pretty
```

The bundle must match `norm-spec/contract-bundle/v1` byte identities. Missing,
altered, extra, symbolic-link, or unsafe-path content fails before execution.
A bundle verifies only under its own suite (`--suite`, default
`norm-spec/a1-cli/v1`; `tests/contract-collect-v2` ships as
`norm-spec/collect-v2-cli/v1`). An executable but incompatible candidate still
runs every case of the requested suite; mismatches produce a complete failure
report, while unavailable execution evidence produces an explicit incomplete
error. There is no sibling, network, registry,
help-text, copied-Schema, empty-success, or skip fallback.

Repository maintainers regenerate, export, and verify the canonical bundle
with:

```bash
bash scripts/update-contract-lock.sh            # the frozen A1 bundle
bash scripts/update-contract-lock.sh tests/contract-collect-v2 norm-spec/collect-v2-cli/v1 24
bash scripts/export-contract-bundle.sh path/to/empty-destination [contract-dir]
bash scripts/check-contract-bundle.sh           # every shipped bundle
```
