# Behavior contract

This directory is the language-neutral compatibility surface for norm-spec.
Inputs are `.norm` files or filesystem layouts; expected results describe
canonical data, error codes, ordering, and exit status.

Rules:

- A fixture change is a contract change and must be reviewed as such.
- Failure to execute an applicable implementation is a test failure, not a skip.
- Absolute temporary paths are normalized before comparison.
- Ordered collections remain ordered; JSON object-key order is ignored.
- Human wording may improve, but stable error codes and field paths may not
  change without a protocol decision.

The initial fixtures establish the A1 baseline. Gate B freezes every documented
CLI behavior before parser implementation begins.

`bundle.lock.json` freezes the exported `norm-spec/a1-cli/v1` execution bundle.
It binds all manifest, requirement, expectation, fixture, layout, and required
Schema files by portable path and SHA-256, then binds that ordered inventory to
the suite ID and 82-case count. Run `scripts/update-contract-lock.sh` after an
approved contract or canonical Schema change. Use
`scripts/export-contract-bundle.sh <empty-destination>` to materialize the exact
repository-independent directory consumed by conformance; do not hand-edit an
export or maintain a second Schema copy.

This directory is frozen. Additive behavior ships as a second bundle with its own
lock and digest: `tests/contract-collect-v2/` carries the 24 batch-collect cases
under `norm-spec/collect-v2-cli/v1`. Both scripts take the bundle and suite as
parameters (`update-contract-lock.sh <dir> <suite> <count>`,
`export-contract-bundle.sh <destination> [dir]`), `norm-spec-conformance --suite`
verifies a bundle only under its own suite, and `check-contract-bundle.sh` runs
every bundle. Every bundle directory is pinned to `eol=lf` in `.gitattributes`
because the lock hashes exact bytes.

`requirements.tsv` is the obligation inventory. Every requirement ID must be
named by at least one `manifest.tsv` case. The manifest has eleven columns:

1. `case_id`
2. `command`
3. `args_json`
4. `fixture`
5. `stdout`
6. `stdout_match`
7. `stderr`
8. `stderr_match`
9. `api_version`
10. `exit_code`
11. comma-separated `covers` requirement IDs

Argument lists are JSON arrays of strings. Portable placeholders are
`{fixture}`, `{root}`, `{outside}`, `{schema}`, `{output}`, `{missing}`, and
`{version}`. Use `-` when an asset or protocol does not apply; an absent stream
must use the `empty` match mode.

JSON success fixtures use `json-exact`: object-key order is ignored but array
order and values are exact. `json-subset` is for diagnostic results: objects
are recursive subsets and arrays are ordered subsequences, allowing additional
diagnostics without weakening the required code, field, or suggestion.
Human-output `contains` fixtures are ordered required lines; `template` also
expands the portable placeholders. `exact` is reserved for byte-for-byte human
output.

Layout fixtures under `layouts/` are three-column TSV recipes with instructions
`dir`, `file`, `copy`, `outside-dir`, `symlink-dir`, and `symlink-file`.
Runners materialize them in isolated roots; `outside-dir` creates a sibling
outside the root and binds `{outside}` to it. A single-file fixture is copied to
an isolated `.norm`, so expected paths never expose the repository checkout.

The Rust Gate B integrity test rejects missing or duplicate requirements/cases,
unknown placeholders and match modes, invalid layout instructions, absent
assets, protocol/command/exit inconsistencies, and incomplete success, error,
or human-mode coverage, with completeness rules per bundle. Gate C executes
every case of both bundles (82 here, 24 in `tests/contract-collect-v2/`)
against the compiled binary in isolated roots; an unavailable command, fixture,
layout instruction, or platform path is a failure rather than a skip.

Intentionally malformed inputs use a suffix such as `.norm.invalid` so
repository-wide dogfood validation does not mistake them for live conventions;
contract runners materialize the `.norm` filename in an isolated fixture root.
