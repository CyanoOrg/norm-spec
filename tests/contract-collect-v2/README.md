# collect/v2 contract bundle

This directory is the language-neutral behavior contract for batch
(multi-target) collect, decided in D020 and fixed in D021. It is a second,
independent bundle: `tests/contract/` remains the frozen
`norm-spec/a1-cli/v1` suite with its 82 cases and digest, byte for byte.

- Suite: `norm-spec/collect-v2-cli/v1`.
- Lock: `bundle.lock.json` binds every manifest, requirement, expectation,
  fixture, layout, and Schema file to the suite ID and case count.
- Protocol under test: `norm-spec/collect/v2` with the common
  `norm-spec/error/v1` envelope.

The file grammar, placeholders, match modes, and layout instructions are the
ones `tests/contract/README.md` defines; nothing here changes them. The
expected responses were constructed from the fixtures independently of the
implementation, including the `sha256:` content digests, and the compiled
binary must reproduce them exactly.

Request stability is covered by two manifest cases with identical arguments
(`collect-v2-two-targets` and `collect-v2-repeat-identical`) that run in
separate processes and must both match the same expectation; byte-level
identity of identical requests is additionally asserted by the facade test in
`tests/collect_api.rs`. The handshake listing and both bundle digests are
checked exactly by `crates/norm-cli/tests/compatibility.rs` and the negative
suite paths by `conformance.rs`.

Maintain it with the same scripts as the A1 bundle, passing the suite:

```bash
scripts/update-contract-lock.sh tests/contract-collect-v2 norm-spec/collect-v2-cli/v1 <count>
scripts/export-contract-bundle.sh <empty-destination> tests/contract-collect-v2
target/debug/norm-spec-conformance --candidate target/debug/norm \
  --contract-dir <export> --suite norm-spec/collect-v2-cli/v1
```

A fixture change is a contract change and must be reviewed as such. The
release archive (D016) still exports only the A1 bundle; shipping this bundle
inside archives is a separate decision.
