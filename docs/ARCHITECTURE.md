# Architecture

## Goals

norm-spec has one implementation of format semantics, usable by the CLI and
framework consumers without Python or Node.js runtime dependencies.

The architecture prioritizes:

1. deterministic cross-platform behavior;
2. explicit, versioned machine contracts;
3. consumer independence;
4. complete errors instead of silent fallback;
5. a small auditable dependency graph.

## Crate boundaries

### `norm-spec`

The repository-root package is the public, high-level Rust facade. It owns
explicit filesystem collection and validation orchestration plus the packaged
Schema and template assets. It returns typed request failures without process
exit codes and reuses `norm-spec-core` for every semantic decision.

Relative collect and validation targets resolve from the caller-supplied root.
The facade performs no environment, network, sibling-checkout, or framework
discovery.

`collect_batch` (D020/D021) extends collection to a bounded target set: it
validates the whole request before reading any convention (target count, root,
then every target), plans one chain per normalized target through the core,
renders a `.norm` shared by several scopes in full once and by reference
afterwards, and enforces one size budget across the batch without truncation.

### `norm-spec-core` (`crates/norm-core`)

Owns parsing, typed format data, schema validation, semantic validation,
collection rules (single-target chains and the batch chain planner
`collect_batch_candidate_paths`), normalized paths, the portable
`content_digest`, the contract-suite registry (`ContractSuite`,
`CONTRACT_SUITES`), and versioned response models. `sha2` is the core's only
hashing dependency and serves `content_digest`; nothing else in the core
reads bytes.

It does not own terminal output, process exits, environment discovery, update
checks, or framework-specific enforcement. File reads enter through explicit
interfaces so behavior can be tested without ambient process state.

### `norm-cli`

Owns CLI arguments, human-readable reporting, JSON serialization, stable exit
codes, and the independent `norm-spec-conformance` process runner. It delegates
filesystem collect and validation plus release-owned Schema/template access to
`norm-spec`; both packages may depend on `norm-spec-core`, and reverse
dependencies are forbidden.

The facade embeds the release schema bundle and may load an explicitly selected
bundle from disk. It passes parsed JSON resources into `norm-core`; the core
compiles Draft 7 with format checks and an in-memory-only reference retriever.
Missing references fail compilation rather than triggering filesystem or
network fallback.

The facade also embeds the seven init templates. The CLI performs explicit
filesystem traversal for scan. Template selection never discovers ambient
files. Scan passes portable directory and symlink observations into
`norm-spec-core`, which owns naming classification, ordering, recurrence, and
coverage aggregation.

The `norm compatibility` command serializes the core-owned compatibility model:
the primary `conformance` object carries the frozen A1 suite digest unchanged,
and `conformanceSuites` lists every suite the product ships, primary first. A
single `--target` stays `collect/v1`; a repeated `--target` or `--batch`
selects `collect/v2`.

`norm-spec-conformance` verifies an explicit candidate and exported bundle
independently: it hashes every locked asset, checks suite identity (`--suite`,
default `norm-spec/a1-cli/v1`; a bundle verifies only under its own suite),
queries compatibility, materializes isolated cases, and compares exits and
streams. The runner does not enter the public Rust facade and no contract
bundle becomes a second Schema source.

## Dependency direction

```text
norm-cli ──> norm-spec ──> norm-spec-core
    └──────────────────────> norm-spec-core
consumers ──> norm-spec or versioned norm-cli contracts
conformance runner ──> explicit norm candidate + exact exported bundle
   bundles: tests/contract (norm-spec/a1-cli/v1, 82, frozen)
            tests/contract-collect-v2 (norm-spec/collect-v2-cli/v1, 24, additive)
norm-spec-core ──X filesystems, process policy, and consumer frameworks
```

## Contract layers

The project versions four identities independently:

- product/crate version: Rust packages and CLI release;
- format compatibility: accepted `.norm` syntax and fields;
- machine API version: JSON output envelopes and error codes (`collect/v1` is
  frozen; `collect/v2` is additive and discovered through the handshake);
- conformance identity: bundle protocol, suite ID, case count, and exact digest,
  one per shipped suite, locked in each bundle's `bundle.lock.json`.

Arrays whose order carries meaning stay ordered. Object-key order is not a
semantic contract. Contract tests compare canonical data and stable fields,
not host-specific absolute paths or incidental error wording.

## Compatibility boundary

The A1 specification and fixtures in this repository define the initial
compatibility baseline; the batch-collect bundle extends it additively without
mutating the frozen A1 bundle or digest. Contract coverage is expanded before parser and
validator behavior lands. External implementations may provide research input,
but they are not runtime dependencies or authorities for this project.
