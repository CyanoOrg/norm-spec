//! Filesystem integration tests for the high-level collect API.

mod support;

use std::path::Path;

use norm_spec::{CollectBatchRequest, CollectRequest, FailureClass, collect, collect_batch};
use support::{Fixture, write_standard_fixture};

fn src_norm() -> &'static str {
    "---\nmetadata:\n  layer: src\n  scope: src/\n  version: \"1.0\"\n---\n\n# Src\n"
}

fn write_batch_fixture(fixture: &Fixture) {
    write_standard_fixture(fixture);
    fixture
        .write("src/.norm", src_norm())
        .unwrap_or_else(|error| panic!("src convention should be written: {error}"));
    fixture
        .write("docs/file.txt", "fixture")
        .unwrap_or_else(|error| panic!("docs file should be written: {error}"));
    fixture
        .write("empty/.keep", "")
        .unwrap_or_else(|error| panic!("empty scope should be written: {error}"));
}

#[test]
fn external_style_collection_preserves_inheritance_order() {
    let fixture = Fixture::new().unwrap_or_else(|error| panic!("fixture should exist: {error}"));
    write_standard_fixture(&fixture);

    let collected = collect(CollectRequest::new(&fixture.path, Path::new("docs")))
        .unwrap_or_else(|error| panic!("collection should succeed: {error}"));
    assert_eq!(collected.target, "docs");
    assert_eq!(collected.norms.len(), 2);
    assert_eq!(collected.norms[0].path, "docs/.norm");
    assert_eq!(collected.norms[1].path, ".norm");
}

#[test]
fn unavailable_target_is_a_typed_operation_failure() {
    let fixture = Fixture::new().unwrap_or_else(|error| panic!("fixture should exist: {error}"));
    let result = collect(CollectRequest::new(
        &fixture.path,
        Path::new("missing-target"),
    ));
    let Err(error) = result else {
        panic!("missing target must fail");
    };
    assert_eq!(error.class(), FailureClass::Operation);
    assert_eq!(error.detail().code, "norm/path/not-found");
    assert_eq!(error.detail().path.as_deref(), Some("missing-target"));
}

fn batch(
    fixture: &Fixture,
    targets: &[&str],
) -> Result<norm_spec::CollectV2Response, norm_spec::ApiError> {
    let paths: Vec<&Path> = targets.iter().map(Path::new).collect();
    collect_batch(CollectBatchRequest::new(&fixture.path, paths))
}

#[test]
fn batch_collection_keeps_request_order_and_references_shared_files() {
    let fixture = Fixture::new().unwrap_or_else(|error| panic!("fixture should exist: {error}"));
    write_batch_fixture(&fixture);

    let response = batch(&fixture, &["docs", "src", "empty"])
        .unwrap_or_else(|error| panic!("batch should succeed: {error}"));
    assert_eq!(response.api_version, "norm-spec/collect/v2");
    assert_eq!(response.root, ".");
    let targets: Vec<_> = response
        .scopes
        .iter()
        .map(|scope| scope.target.as_str())
        .collect();
    assert_eq!(targets, ["docs", "src", "empty"]);

    // The first scope that sees a file carries it in full, most-specific-first.
    assert_eq!(response.scopes[0].norms.len(), 2);
    assert_eq!(response.scopes[0].norms[0].path, "docs/.norm");
    assert_eq!(
        response.scopes[0].norms[0].digest,
        "sha256:2502a17fd5835dee6c691cd1331d5e9135b6a12aad94ecfe010ae20f98181938"
    );
    assert!(
        response.scopes[0]
            .norms
            .iter()
            .all(|entry| !entry.is_reference())
    );

    // Later scopes carry a reference at the same chain position and keep their
    // own file in full; the root digest is identical to the full entry.
    assert_eq!(response.scopes[1].norms.len(), 2);
    assert_eq!(response.scopes[1].norms[0].path, "src/.norm");
    assert!(!response.scopes[1].norms[0].is_reference());
    assert!(response.scopes[1].norms[1].is_reference());
    assert_eq!(response.scopes[1].norms[1].path, ".norm");
    assert_eq!(
        response.scopes[1].norms[1].digest,
        response.scopes[0].norms[1].digest
    );
    assert_eq!(response.scopes[1].norms[1].frontmatter, None);
    assert_eq!(response.scopes[1].norms[1].body, None);
    assert!(response.scopes[1].norms[1].parsed().is_none());

    // A directory without its own .norm still inherits the root, as a reference.
    assert_eq!(response.scopes[2].norms.len(), 1);
    assert_eq!(response.scopes[2].norms[0].path, ".norm");
    assert!(response.scopes[2].norms[0].is_reference());
}

#[test]
fn request_order_not_specificity_decides_which_scope_carries_the_full_entry() {
    let fixture = Fixture::new().unwrap_or_else(|error| panic!("fixture should exist: {error}"));
    write_batch_fixture(&fixture);

    let response = batch(&fixture, &["src", "docs"])
        .unwrap_or_else(|error| panic!("batch should succeed: {error}"));
    assert_eq!(response.scopes[0].target, "src");
    assert!(!response.scopes[0].norms[1].is_reference());
    assert!(response.scopes[1].norms[1].is_reference());
}

#[test]
fn batch_collapses_repeated_and_file_equivalent_targets() {
    let fixture = Fixture::new().unwrap_or_else(|error| panic!("fixture should exist: {error}"));
    write_batch_fixture(&fixture);

    let response = batch(&fixture, &["docs/file.txt", "docs", "src", "./src"])
        .unwrap_or_else(|error| panic!("batch should succeed: {error}"));
    let targets: Vec<_> = response
        .scopes
        .iter()
        .map(|scope| scope.target.as_str())
        .collect();
    assert_eq!(targets, ["docs", "src"]);
    assert_eq!(response.scopes[0].norms[0].path, "docs/.norm");
}

#[test]
fn batch_validates_every_target_before_reading_any_convention() {
    let fixture = Fixture::new().unwrap_or_else(|error| panic!("fixture should exist: {error}"));
    write_batch_fixture(&fixture);
    fixture
        .write("broken/.norm", "---\nmetadata: [\n")
        .unwrap_or_else(|error| panic!("broken convention should be written: {error}"));

    // The malformed convention comes first in request order, but the missing
    // target is a request-validation failure and is reported as such.
    let Err(error) = batch(&fixture, &["broken", "missing"]) else {
        panic!("a missing target must fail the whole request");
    };
    assert_eq!(error.class(), FailureClass::Operation);
    assert_eq!(error.detail().code, "norm/path/not-found");
    assert_eq!(error.detail().path.as_deref(), Some("missing"));

    let Err(error) = batch(&fixture, &["docs", "src", "missing"]) else {
        panic!("a missing target must fail the whole request");
    };
    assert_eq!(error.detail().code, "norm/path/not-found");
}

#[test]
fn batch_rejects_more_than_eight_targets_as_usage() {
    let fixture = Fixture::new().unwrap_or_else(|error| panic!("fixture should exist: {error}"));
    write_batch_fixture(&fixture);
    let nine = ["docs"; 9];
    let Err(error) = batch(&fixture, &nine) else {
        panic!("nine targets must fail");
    };
    assert_eq!(error.class(), FailureClass::Usage);
    assert_eq!(error.detail().code, "norm/usage/target-limit");
    assert_eq!(error.detail().field.as_deref(), Some("--target"));

    let eight = ["docs"; 8];
    let response = batch(&fixture, &eight)
        .unwrap_or_else(|error| panic!("eight targets are within the cap: {error}"));
    assert_eq!(response.scopes.len(), 1);
}

#[test]
fn batch_requires_at_least_one_target() {
    let fixture = Fixture::new().unwrap_or_else(|error| panic!("fixture should exist: {error}"));
    write_batch_fixture(&fixture);
    let Err(error) = batch(&fixture, &[]) else {
        panic!("an empty batch must fail");
    };
    assert_eq!(error.class(), FailureClass::Usage);
    assert_eq!(error.detail().code, "norm/usage/missing-argument");
}

#[test]
fn batch_fails_above_the_shared_budget_without_truncating() {
    let fixture = Fixture::new().unwrap_or_else(|error| panic!("fixture should exist: {error}"));
    write_batch_fixture(&fixture);
    let padding = "p".repeat(70);
    let large = format!("{padding}\n").repeat(4_000);
    fixture
        .write(
            "large/.norm",
            &format!(
                "---\nmetadata:\n  layer: large\n  scope: large/\n  version: \"1.0\"\n---\n\n# Large\n\n{large}"
            ),
        )
        .unwrap_or_else(|error| panic!("large convention should be written: {error}"));

    let Err(error) = batch(&fixture, &["large", "docs"]) else {
        panic!("an over-budget batch must fail");
    };
    assert_eq!(error.class(), FailureClass::Operation);
    assert_eq!(error.detail().code, "norm/collect/budget-exceeded");

    // Reference entries never count against the budget: the same large file
    // seen through an ancestor is rendered once.
    let response = batch(&fixture, &["docs", "src"])
        .unwrap_or_else(|error| panic!("a small batch should succeed: {error}"));
    assert_eq!(response.scopes.len(), 2);
}

#[test]
fn identical_batch_requests_are_byte_identical() {
    let fixture = Fixture::new().unwrap_or_else(|error| panic!("fixture should exist: {error}"));
    write_batch_fixture(&fixture);
    let first = batch(&fixture, &["docs", "src"])
        .unwrap_or_else(|error| panic!("batch should succeed: {error}"));
    let second = batch(&fixture, &["docs", "src"])
        .unwrap_or_else(|error| panic!("batch should succeed: {error}"));
    let first_bytes = serde_json::to_string(&first)
        .unwrap_or_else(|error| panic!("first response should serialize: {error}"));
    let second_bytes = serde_json::to_string(&second)
        .unwrap_or_else(|error| panic!("second response should serialize: {error}"));
    assert_eq!(first_bytes, second_bytes);
    assert!(first_bytes.contains("\"apiVersion\":\"norm-spec/collect/v2\""));

    let reversed = batch(&fixture, &["src", "docs"])
        .unwrap_or_else(|error| panic!("batch should succeed: {error}"));
    let reversed_bytes = serde_json::to_string(&reversed)
        .unwrap_or_else(|error| panic!("reversed response should serialize: {error}"));
    assert_ne!(first_bytes, reversed_bytes);
}
