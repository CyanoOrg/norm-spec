use std::{
    collections::BTreeMap,
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};

use norm_spec_core::{
    COLLECT_V2_MAX_TARGETS, COLLECT_V2_SIZE_BUDGET_BYTES, CollectResponse, CollectV2Response,
    CollectedEntry, CollectedNorm, CollectedScope, ErrorDetail, ParseOptions, ParsedNorm,
    collect_batch_candidate_paths, collect_candidate_paths, content_digest, parse_norm,
    project_path,
};

use crate::{
    ApiError,
    paths::{canonical_root, display_path, path_error, requested_path},
};

/// Explicit inputs for one inherited convention collection.
#[derive(Clone, Copy, Debug)]
pub struct CollectRequest<'a> {
    root: &'a Path,
    target: &'a Path,
    legacy_format: bool,
}

impl<'a> CollectRequest<'a> {
    /// Construct a request whose relative target is resolved from `root`.
    #[must_use]
    pub const fn new(root: &'a Path, target: &'a Path) -> Self {
        Self {
            root,
            target,
            legacy_format: false,
        }
    }

    /// Enable or disable the explicitly supported pre-A1 input format.
    #[must_use]
    pub const fn legacy_format(mut self, enabled: bool) -> Self {
        self.legacy_format = enabled;
        self
    }
}

/// Explicit inputs for one batch (multi-target) convention collection.
///
/// Every target is validated before any convention is read; see
/// [`collect_batch`] for the fixed semantics.
#[derive(Clone, Debug)]
pub struct CollectBatchRequest<'a> {
    root: &'a Path,
    targets: Vec<&'a Path>,
    legacy_format: bool,
}

impl<'a> CollectBatchRequest<'a> {
    /// Construct a batch request whose relative targets resolve from `root`.
    #[must_use]
    pub fn new(root: &'a Path, targets: impl IntoIterator<Item = &'a Path>) -> Self {
        Self {
            root,
            targets: targets.into_iter().collect(),
            legacy_format: false,
        }
    }

    /// Enable or disable the explicitly supported pre-A1 input format.
    #[must_use]
    pub const fn legacy_format(mut self, enabled: bool) -> Self {
        self.legacy_format = enabled;
        self
    }
}

struct ResolvedTarget {
    relative_target: PathBuf,
    target_is_file: bool,
}

struct ReadCandidate {
    digest: String,
    len: usize,
    parsed: ParsedNorm,
}

/// Collect inherited `.norm` files from most-specific target to project root.
///
/// # Errors
///
/// Returns [`ApiError`] when the explicit paths are unavailable or escape the
/// root, a convention file is a symbolic link, or a collected file cannot be
/// read or parsed.
pub fn collect(request: CollectRequest<'_>) -> Result<CollectResponse, ApiError> {
    let root = canonical_root(request.root, "collection root")?;
    let target = resolve_target(&root, request.target)?;
    let candidates = collect_candidate_paths(&target.relative_target, target.target_is_file)
        .map_err(|error| {
            ApiError::usage(
                ErrorDetail::new("norm/path/outside-root", error.to_string())
                    .with_path(project_path(&target.relative_target)),
            )
        })?;
    let mut norms = Vec::new();
    for candidate in candidates {
        if let Some(read) = read_candidate(&root, &candidate, request.legacy_format)? {
            norms.push(CollectedNorm::new(project_path(&candidate), read.parsed));
        }
    }
    Ok(CollectResponse::new(
        project_path(&target.relative_target),
        norms,
    ))
}

/// Collect inherited `.norm` files for several targets in one operation.
///
/// The request is validated as a whole before any convention is read, so any
/// failure is one typed error with no partial response. Scopes keep request
/// order, a repeated target or a file together with its parent collapses into
/// the earlier scope, and a `.norm` file shared by several scopes is rendered
/// in full once (first scope in request order) and by reference afterwards.
/// A scope without conventions is empty and successful. Identical requests
/// produce identical responses.
///
/// # Errors
///
/// Returns a usage [`ApiError`] when the request names no target
/// (`norm/usage/missing-argument`) or more than [`COLLECT_V2_MAX_TARGETS`]
/// targets (`norm/usage/target-limit`), the same failures as [`collect`] for
/// the root and every target, and an operation failure
/// (`norm/collect/budget-exceeded`) when the full-content bytes exceed
/// [`COLLECT_V2_SIZE_BUDGET_BYTES`]. Content is never truncated.
pub fn collect_batch(request: CollectBatchRequest<'_>) -> Result<CollectV2Response, ApiError> {
    let CollectBatchRequest {
        root: root_input,
        targets,
        legacy_format,
    } = request;
    if targets.is_empty() {
        return Err(ApiError::usage(
            ErrorDetail::new(
                "norm/usage/missing-argument",
                "Batch collect requires at least one target.",
            )
            .with_field("--target"),
        ));
    }
    if targets.len() > COLLECT_V2_MAX_TARGETS {
        return Err(ApiError::usage(
            ErrorDetail::new(
                "norm/usage/target-limit",
                format!(
                    "Batch collect accepts at most {COLLECT_V2_MAX_TARGETS} targets; the request named {}.",
                    targets.len()
                ),
            )
            .with_field("--target"),
        ));
    }
    let root = canonical_root(root_input, "collection root")?;
    let mut resolved = Vec::with_capacity(targets.len());
    for target in &targets {
        resolved.push(resolve_target(&root, target)?);
    }
    let scopes = collect_batch_candidate_paths(
        resolved
            .iter()
            .map(|target| (target.relative_target.as_path(), target.target_is_file)),
    )
    .map_err(|error| {
        ApiError::usage(ErrorDetail::new(
            "norm/path/outside-root",
            error.to_string(),
        ))
    })?;

    let mut digests: BTreeMap<String, String> = BTreeMap::new();
    let mut rendered_bytes = 0usize;
    let mut collected = Vec::with_capacity(scopes.len());
    for chain in scopes {
        let mut norms = Vec::new();
        for candidate in &chain.candidates {
            let path = project_path(candidate);
            if let Some(digest) = digests.get(&path) {
                norms.push(CollectedEntry::reference(path, digest.clone()));
                continue;
            }
            let Some(read) = read_candidate(&root, candidate, legacy_format)? else {
                continue;
            };
            rendered_bytes = rendered_bytes.saturating_add(read.len);
            if rendered_bytes > COLLECT_V2_SIZE_BUDGET_BYTES {
                return Err(ApiError::operation(ErrorDetail::new(
                    "norm/collect/budget-exceeded",
                    format!(
                        "The batch would render {rendered_bytes} bytes of convention content, above the {COLLECT_V2_SIZE_BUDGET_BYTES}-byte budget; content is never truncated."
                    ),
                )));
            }
            digests.insert(path.clone(), read.digest.clone());
            norms.push(CollectedEntry::full(path, read.digest, read.parsed));
        }
        collected.push(CollectedScope::new(project_path(&chain.target), norms));
    }
    Ok(CollectV2Response::new(collected))
}

fn resolve_target(root: &Path, target: &Path) -> Result<ResolvedTarget, ApiError> {
    let requested = requested_path(root, target);
    let target = fs::canonicalize(&requested).map_err(|error| {
        ApiError::operation(
            ErrorDetail::new(
                if error.kind() == ErrorKind::NotFound {
                    "norm/path/not-found"
                } else {
                    "norm/path/read"
                },
                format!("The collection target is unavailable: {error}"),
            )
            .with_path(display_path(Some(root), &requested)),
        )
    })?;
    if !target.starts_with(root) {
        return Err(ApiError::usage(
            ErrorDetail::new(
                "norm/path/outside-root",
                "The collection target resolves outside the project root.",
            )
            .with_path(display_path(Some(root), &target)),
        ));
    }
    let relative_target = target.strip_prefix(root).map_err(|error| {
        ApiError::usage(
            ErrorDetail::new(
                "norm/path/outside-root",
                format!("The collection target is not relative to its root: {error}"),
            )
            .with_path(display_path(Some(root), &target)),
        )
    })?;
    let target_is_file = target.is_file();
    if !target_is_file && !target.is_dir() {
        return Err(ApiError::operation(
            ErrorDetail::new(
                "norm/path/not-directory",
                "The collection target is neither a file nor a directory.",
            )
            .with_path(project_path(relative_target)),
        ));
    }
    Ok(ResolvedTarget {
        relative_target: relative_target.to_path_buf(),
        target_is_file,
    })
}

fn read_candidate(
    root: &Path,
    candidate: &Path,
    legacy_format: bool,
) -> Result<Option<ReadCandidate>, ApiError> {
    let path = root.join(candidate);
    let metadata = match fs::symlink_metadata(&path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(ApiError::operation(path_error(
                Some(root),
                candidate,
                error.kind(),
                "convention file",
                &error.to_string(),
            )));
        }
    };
    if metadata.file_type().is_symlink() {
        return Err(ApiError::operation(
            ErrorDetail::new(
                "norm/path/symlink-norm",
                "A .norm convention file must not be a symbolic link.",
            )
            .with_path(project_path(candidate)),
        ));
    }
    let contents = fs::read_to_string(&path).map_err(|error| {
        ApiError::operation(path_error(
            Some(root),
            candidate,
            error.kind(),
            "convention file",
            &error.to_string(),
        ))
    })?;
    let parsed = parse_norm(&contents, ParseOptions { legacy_format }).map_err(|error| {
        ApiError::operation(
            ErrorDetail::new(error.code(), error.message()).with_path(project_path(candidate)),
        )
    })?;
    Ok(Some(ReadCandidate {
        digest: content_digest(contents.as_bytes()),
        len: contents.len(),
        parsed,
    }))
}
