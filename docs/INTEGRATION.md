# Integration Guide

norm-spec is useful without an agent plugin. The standalone `norm` CLI is the
canonical executable path for discovering compatibility, scanning an unrelated
project, creating conventions, collecting inheritance, and validating results.
The optional canonical Skill adds an assisted agent workflow while continuing
to call the same engine.

## Integration lanes

| Lane | Use it for | Semantic authority |
|---|---|---|
| Standalone CLI | Humans, scripts, CI, and plugin-free project adoption | `norm` machine protocols |
| Rust facade | In-process Rust collection and validation | `norm-spec/rust-api/v1` |
| Canonical Skill | Assisted collect, obey, validate, author, and diagnosis | Compatible `norm` candidate |
| Host adapter | Automatic lifecycle injection, presentation, or enforcement | Downstream adapter plus pinned norm-spec contract |

The Skill and host adapters must not reimplement YAML parsing, inheritance
collection, Schema selection, or semantic validation. A missing or incompatible
engine is an explicit failure, not an empty ruleset or successful skip.

## Install a development candidate

Until the first public release and registry publication, install from an exact
Git revision or an explicitly reviewed checkout. Do not use an unpinned moving
branch as a production dependency.

For target-specific release archives, checksum and conformance verification,
the canonical Skill, MSRV, upgrades, rollback, and uninstall, see
`docs/INSTALLATION.md`.

From an exact checkout:

```bash
cargo install --path crates/norm-cli --locked
```

From Git, replace the revision with the reviewed commit:

```bash
cargo install --git https://github.com/CyanoOrg/norm-spec \
  --rev <exact-commit> \
  --package norm-spec-cli \
  --locked
```

Verify the installed candidate before using it:

```bash
norm --version
norm compatibility --pretty
```

Require a successful `norm-spec/compatibility/v1` response. Compare exact
format, machine API, Rust API, suite, case count, and contract digest fields
needed by the integration; do not infer compatibility from product version or
help output.

The install command pins the exact CLI version after all three `0.1.0`
packages resolve from the public registry.

```bash
cargo install norm-spec-cli --version '=0.1.0' --locked
```

Continue using an exact Git revision until `norm-spec-cli 0.1.0` itself
resolves from crates.io.

## Adopt an unrelated project without a plugin

Set `PROJECT_ROOT` to the project being adopted. Start by observing structure;
scan does not infer conventions:

```bash
norm scan --root "$PROJECT_ROOT" --text
```

Initialize a suitable embedded starter. The root profile models a documentation
root; choose a different profile or author a base A1 declaration when that
model does not fit:

```bash
norm init --profile root --output "$PROJECT_ROOT/.norm" --json --pretty
```

An initialized template is not automatically valid for the project. Review its
scope, remove irrelevant declarations, replace generated values, and create
every required file, directory, and reference target.

Add a more specific convention where a subtree has distinct rules. For example:

```bash
norm init \
  --profile convention \
  --output "$PROJECT_ROOT/docs/.norm" \
  --json \
  --pretty
```

Collect for the exact work target and inspect every most-specific-first entry:

```bash
norm collect \
  --root "$PROJECT_ROOT" \
  --target "$PROJECT_ROOT/docs" \
  --pretty
```

Complete adoption only after strict project validation succeeds:

```bash
norm validate --all --root "$PROJECT_ROOT" --strict --json --pretty
```

Machine-mode failures use versioned JSON on stdout and a non-zero exit. Keep
stderr empty as the protocol declares. Automation must assert the exit, API
version, stable diagnostic code, and relevant field or path; mutable human
messages are not compatibility fields.

The permanent repository lane `scripts/check-standalone-adoption.sh` performs
this lifecycle from packaged `.crate` candidates. It removes the temporary
package sources and build tree before the final failure smoke, so a source or
sibling checkout cannot silently satisfy runtime asset discovery.

## Use the canonical Skill

The framework-neutral Skill is the self-contained directory
`skills/norm-spec/`:

```text
skills/norm-spec/
├── SKILL.md
└── references/
    ├── authoring.md
    └── field-reference.md
```

Copy that entire directory into a host-supported Skill location, preserving the
relative references. Follow the host's own installation and discovery guidance;
this repository intentionally does not ship host UI metadata or marketplace
configuration. A downstream Plugin may add thin host-specific metadata without
changing the canonical workflow.

Before asking an agent to use the Skill, make a compatible `norm` executable
available in its execution environment. The Skill will:

1. verify `norm-spec/compatibility/v1`;
2. collect for the explicit root and target;
3. translate all applicable declarations into a working checklist;
4. strictly validate relevant results;
5. use engine-backed authoring and diagnostic commands.

The Skill is assisted guidance, not automatic enforcement. Installing it does
not prove session injection, path-aware tool interception, or unbypassable
policy. Those claims require a separately tested host adapter.

## Maintainer verification

Run the product-local Skill and standalone gates together with the normal Rust
quality suite:

```bash
python3 /path/to/skill-creator/scripts/quick_validate.py skills/norm-spec
cargo test -p norm-spec-cli --test skill_contract
cargo test -p norm-spec-cli --test skill_workflow
bash scripts/check-standalone-adoption.sh
```

The repository tests require exactly the three canonical Skill files, reject
host metadata and local paths, install the Skill directory in isolation,
execute every documented Skill CLI example, and exercise nested collection,
authoring, invalid-reference repair, and missing-CLI failure behavior.

## Downstream adapter boundary

Automatic injection and enforcement stay outside this repository. A downstream
adapter must pin an exact upstream revision, tag, or versioned contract; verify
compatibility; preserve fail-closed behavior; and test its own event lifecycle,
path resolution, permissions, tool coverage, and presentation. It must not copy
the parser, schemas, validator, or contract fixtures into a new authority.

### Host lifecycle and request verification

A host can offer explicit target collection, automatic request-scoped
delivery, or preparation before a mutation. Describe the behaviors
supported by the host and the requests that establish them. The
standalone CLI and canonical Skill offer the explicit workflow.

For automatic request-scoped delivery, track the workspace root and
the current operation's targets. Recently observed paths can help
discover targets. Recompute the requested scopes when work completes,
a target moves, or workspace observations become stale. An empty
inheritance chain, a failed collection, and a limit error each call
for a distinct result. Preserve the engine's whole-request failure.
Reconsider a confirmed stale discovery hint before issuing a fresh
request. When a required target fails, surface the cause with the
applicable scope.

Before a mutation, resolve the planned target or the existing parent
of a new file. Deliver its rules and the relevant references before
the model makes the final write decision. A host that first learns the
destination from a pending write can defer execution, refresh the
applicable rules, and let the model reconsider. If the host offers
guarded writes, bind approval or preparation to the actual effects and
rule identity at the execution boundary. Only typed, independently
checkable rules can support claims about mechanical enforcement.

A controlled write tool can issue a single-use receipt together with the
rule projection. On commit, compare the workspace, exact proposed change,
and freshly collected rule identities. Exercise preparation and writing
in the same model reply, a changed declaration or proposed change,
re-preparation, and replay. This receipt applies to mutations routed
through that tool.

Keep the current rules in a replaceable request projection identified
by source, workspace, and scope. Rebuild that projection from current
declarations after compaction or resume. Audit records can retain the
rule paths, digests, and diagnostics. An ordinary history item
containing the result of an explicit collect can carry old text
forward. A host claiming full retirement should account for those
results and for summaries as well as its automatic reminder.
Invalidate the affected projection and navigation data from actual
changes, including changes made outside the agent. Use the path or
confirmed effects for each tool call when several mutations finish in
parallel.

#### Verify a scope handoff

Complete an edit in A and begin an edit in B in the same turn. Use
distinct rule markers for A and B and one marker for their shared
ancestor. Capture the actual provider request that issues the first
B edit and check the file state before the tool runs. A host claiming
both preparation before the write and scope retirement should show B's
rules before the edit, one copy of the ancestor, and no active A-only
text once A is complete.

Repeat with a failed exploratory read, a vanished old target, an empty
or invalid declaration, and a parallel edit that changes both a
`.norm` and a regular file. Check empty results, reported errors, recovery,
compaction, and resume independently. Record how the user or
model sees an unavailable result and which sources remain in the
actual request. When a host cannot provide a complete scope
lifecycle, describe its measured delivery boundary.

### Batch collect discovery and adoption

`collect/v1` accepts exactly one target and stays frozen. Batch collection is
`collect/v2` (D020/D021): repeat `--target`, or add `--batch` to a single
target, and the response carries one scope per target in request order, each
most-specific-first, with a `sha256:` digest on every entry. A `.norm` shared
by several scopes is rendered in full once and appears elsewhere as a
`{"path","digest"}` reference entry, so a consumer that already projects v1
`norms` can consume full entries unchanged and skip references.

Discover it before use; do not infer it from the product version:

```bash
norm compatibility --pretty
```

Gate the protocol and the suite you verify against in the same handshake:
`machineApis` lists `norm-spec/collect/v2` and `conformanceSuites` lists
`norm-spec/collect-v2-cli/v1` beside the primary A1 identity. The runner
verifies a bundle only under its own suite:

```bash
norm-spec-conformance --candidate /exact/path/to/norm \
  --contract-dir /exact/path/to/exported-bundle \
  --suite norm-spec/collect-v2-cli/v1
```

Adopt deliberately: bump the pinned upstream version, replace the per-target
fan-out and projection-layer merge with one `collect/v2` call per step, and
keep the per-scope chain order the engine returns. The whole request fails
with one `norm-spec/error/v1` envelope — `norm/usage/target-limit` above 8
targets, `norm/usage/missing-argument` without one, the v1 path codes for the
root and every target, and `norm/collect/budget-exceeded` when the rendered
bytes exceed 262,144 — so treat any error as state drift to surface, never as
an empty ruleset. The release archive still exports only the A1 bundle.
