# Roadmap

## 0.1 — Initial Rust release

Goal: publish a self-contained `.norm` specification, Rust semantic engine, and
portable CLI with explicit format and machine contracts.

### Alpha

- Governance, architecture, and behavior contract.
- A1 parser and versioned parse output.
- Path-scoped collect with deterministic output.
- Draft 7 schema and semantic validation.
- `init` and structural `scan` parity.
- Consumer-resolvable Rust and machine compatibility discovery.
- Consumer-neutral conformance and standalone adoption evidence.
- One canonical framework-neutral norm-spec Skill.

### Beta

- Linux, macOS, and Windows release artifacts.
- A1 contract coverage across the frozen fixture set.
- Real downstream consumer evidence against a pinned Rust and machine contract.
- Self-hosted validation of this repository.

### Stable

- `v0.1.0` was released on 2026-11-27.
  [Stable Release](https://github.com/CyanoOrg/norm-spec/releases/tag/v0.1.0)
- Release-quality review is green.
- The Rust library and CLI satisfy the documented A1 contract.
- Installation and compatibility documentation is complete.
- RC soak satisfied: two independent downstream adapters consume
  `0.1.0-rc.1` in published releases (dsh-norm-spec 0.1.0 stable is the
  first; pi-norm-spec's first public beta is the second) plus a soak
  window after the second ships; promotion then rests with the
  maintainer.

## 0.2 — Batch collect

Goal: ship the post-stable additive backlog without touching the frozen A1
contract.

### Alpha

- D020 semantics with the D021 wire shape (done 2026-11-30 on `main`).
- A second locked bundle, `norm-spec/collect-v2-cli/v1` with 24 cases; the A1
  bundle and digest are byte-identical.
- `collect_batch` in the facade, repeatable `--target` and `--batch` on the
  CLI, `conformanceSuites` discovery, and `--suite` in the runner.

### Release candidate

- `0.2.0-rc.1` from one exact release-preparation commit. The archive keeps the
  D016 inventory (A1 bundle only) and the canonical Skill.
- Downstream rehearsal: the family SDK parses the new handshake
  (`conformanceSuites`) and the adapters pin the candidate deliberately.

### Stable

- `v0.2.0` after the RC rechecks, published core → facade → CLI.
  [Execution plan](docs/planning/v0.2-execution.md)

## Later

The A1 contract remains evolvable until multiple real consumers demonstrate
that the format is stable enough to receive a separate stable-format
identifier.

Post-stable additive backlog: batch (multi-target) collect as
`collect/v2` — decided in D020, specified in
`docs/planning/batch-collect-proposal.md`, wire shape fixed in D021.
Implementation is complete: 24 locked cases in `tests/contract-collect-v2`
and the engine, facade, CLI, handshake, and runner changes land through one
pull request. It ships with the next minor release; the release itself is a
separate maintainer checkpoint and the D016 archive still exports only the A1
bundle.
