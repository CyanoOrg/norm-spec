# Changelog

All notable changes are documented here. The project follows Semantic
Versioning and keeps changes under `[Unreleased]` until release preparation.

## [Unreleased]

## [0.2.0-rc.1] - 2026-12-02

### Added

- Batch (multi-target) collect as `norm-spec/collect/v2` (D020; wire shape
  fixed in D021). A repeatable `--target`, or `--batch` with one target,
  returns one response of request-ordered scopes; entries are
  most-specific-first and carry a `sha256:` content digest, and a `.norm`
  shared by several scopes is rendered in full once and by reference
  afterwards. The whole request is validated before any convention is read,
  at most 8 targets are accepted, and one 256 KiB budget spans the batch
  without truncation. A single `--target` without `--batch` remains
  `collect/v1` byte for byte. The Rust facade gains `CollectBatchRequest` and
  `collect_batch` under the unchanged `norm-spec/rust-api/v1`.
- The canonical Skill documents batch collect for multi-directory work: one
  repeat-`--target` example, request order, reference entries, and the 8-target
  cap; the Skill contract test executes the example and asserts the
  reference-entry shape.
- The compatibility handshake lists `norm-spec/collect/v2` under
  `machineApis` and every suite under a new `conformanceSuites` array; the
  existing `conformance` object is unchanged.
- A second locked contract bundle, `tests/contract-collect-v2`, under suite
  `norm-spec/collect-v2-cli/v1` with 24 cases. The frozen A1 bundle and
  digest are untouched. `norm-spec-conformance --suite`,
  `scripts/update-contract-lock.sh`, and `scripts/export-contract-bundle.sh`
  take the suite as a parameter, and `scripts/check-contract-bundle.sh`
  verifies every bundle.

## [0.1.0] - 2026-11-26

### Changed

- Promote the `0.1.0-rc.1` A1 baseline to the first stable release. The format,
  machine APIs, and frozen 82-case conformance suite retain their identities.

## [0.1.0-rc.1] - 2026-08-12

### Added

- Rust workspace governance and standalone architecture.
- Frozen Gate B behavior contract: 91 language-neutral requirements, 82 cases,
  cross-cutting fixtures/layouts, and complete command/flag/protocol coverage.
- Independent public `0.1` product line and canonical GitHub repository policy.
- Security and community contribution policies and issue templates.
- Reproducible public-history checks and commit-pinned CI actions.
- Versioned five-command and error protocols with a static integrity gate that
  rejects missing coverage, invalid protocol/stream/exit combinations, and
  missing or orphan assets.
- Maintained deserialize-only YAML parsing, A1 and explicit legacy-format
  support, and versioned parse/error response models in `norm-core`.
- Executable global help/version and `norm parse`, with all 17 frozen
  global/parse cases asserted against the compiled binary in isolated roots.
- Deterministic, root-contained `norm collect` with file targets, explicit
  legacy parsing, canonical outside-root rejection, `.norm` symlink rejection,
  most-specific-first inheritance, and all 11 frozen collect cases executable.
- Offline Draft 7, profile, lifecycle, single-source, and reference validation;
  versioned human/machine `norm validate` output; embedded or explicitly
  selected schema bundles; and all 35 frozen validate cases executable.
- Self-contained `norm init` with seven embedded, strictly validated profile
  templates; deterministic `norm scan` structure, naming, recurrence, symlink,
  and coverage reports; and all 19 frozen init/scan cases executable.
- Repository-root `norm-spec` Rust facade with packaged Schema/template assets,
  typed collect and validation requests and failures, CLI delegation without a
  second orchestration copy, workspace package verification, and an
  exact-revision external Cargo consumer gate.
- Machine-default `norm compatibility` discovery with exact product, format,
  Rust API, machine API, bundle, report, suite-count, and contract-digest
  identity.
- Reproducible SHA-256 locking and export of the 82-case A1 CLI bundle plus the
  independent `norm-spec-conformance` runner, complete/incomplete reports,
  fail-closed candidate and bundle handling, package verification, and CI.
- Cross-platform standalone adoption from packaged candidates, including
  source-free final smoke coverage for scan, init, collect, strict validation,
  compatibility discovery, and stable machine failures.
- A canonical framework-neutral norm-spec Skill with self-contained authoring
  and field references, fail-closed engine use, executable command examples,
  isolated installation checks, and forward workflow tests.
- Versioned native release-candidate archives for Linux x86-64, macOS Apple
  Silicon and Intel, and Windows x86-64, containing both executables, the exact
  locked contract bundle, canonical Skill, release manifest, and SHA-256
  checksum.
- Extracted-archive verification for safe paths, exact inventory, source and
  compatibility identity, complete 82-case conformance, and source-free
  standalone adoption.
- An explicit Rust 1.97 MSRV policy and hosted verification lane, fixed native
  runner targets, and commit-pinned direct artifact upload without publication
  authority.
- Binary/source/Skill installation plus checksum, upgrade, rollback, and
  uninstall guidance.
- Self-describing crates.io metadata, README and MIT license content for all
  three packages, plus normalized-manifest, source-revision, and package-content
  gates.
- The `v0.1.0-rc.1` exact-candidate release procedure, public-distribution
  boundaries, serial package order, and maintainer checkpoints.
