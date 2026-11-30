//! Deterministic collection path rules independent of filesystem I/O.

use std::{
    error::Error,
    fmt,
    path::{Component, Path, PathBuf},
};

/// Failure to express a collection target relative to its project root.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CollectPathError {
    /// The supplied path is absolute or contains a parent traversal.
    OutsideRoot,
}

impl fmt::Display for CollectPathError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("the collection target is not a contained relative path")
    }
}

impl Error for CollectPathError {}

/// Return candidate `.norm` paths from the most-specific directory to root.
///
/// A file target begins at its parent directory. A directory target begins at
/// the directory itself. The returned paths are relative to the project root.
///
/// # Errors
///
/// Returns [`CollectPathError::OutsideRoot`] when `target` is absolute or
/// contains a parent-directory component.
pub fn collect_candidate_paths(
    target: &Path,
    target_is_file: bool,
) -> Result<Vec<PathBuf>, CollectPathError> {
    let target = contained_relative_path(target)?;
    let mut directory = if target_is_file {
        target
            .parent()
            .unwrap_or_else(|| Path::new(""))
            .to_path_buf()
    } else {
        target
    };
    let mut candidates = Vec::new();

    loop {
        candidates.push(if directory.as_os_str().is_empty() {
            PathBuf::from(".norm")
        } else {
            directory.join(".norm")
        });
        if !directory.pop() {
            break;
        }
    }

    Ok(candidates)
}

/// One normalized batch scope: the root-relative target directory and its chain.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScopeChain {
    /// Normalized target directory relative to the root; empty for the root.
    pub target: PathBuf,
    /// Candidate `.norm` paths from the most-specific directory to root.
    pub candidates: Vec<PathBuf>,
}

/// Return one candidate chain per normalized target, collapsing repeats.
///
/// Every target is normalized before any identity decision: a file target
/// begins at its parent directory, so a repeated target and a file together
/// with its parent collapse into the earlier scope. Ancestor-overlapping
/// targets remain distinct scopes. Scopes keep request order.
///
/// # Errors
///
/// Returns [`CollectPathError::OutsideRoot`] when any target is absolute or
/// contains a parent-directory component.
pub fn collect_batch_candidate_paths<'a>(
    targets: impl IntoIterator<Item = (&'a Path, bool)>,
) -> Result<Vec<ScopeChain>, CollectPathError> {
    let mut scopes: Vec<ScopeChain> = Vec::new();
    for (target, target_is_file) in targets {
        let normalized = contained_relative_path(target)?;
        let directory = if target_is_file {
            normalized
                .parent()
                .unwrap_or_else(|| Path::new(""))
                .to_path_buf()
        } else {
            normalized
        };
        if scopes.iter().any(|scope| scope.target == directory) {
            continue;
        }
        scopes.push(ScopeChain {
            target: directory,
            candidates: collect_candidate_paths(target, target_is_file)?,
        });
    }
    Ok(scopes)
}

/// Render a root-relative project path with portable separators.
#[must_use]
pub fn project_path(path: &Path) -> String {
    let rendered = path.to_string_lossy().replace('\\', "/");
    if rendered.is_empty() {
        ".".to_owned()
    } else {
        rendered
    }
}

fn contained_relative_path(path: &Path) -> Result<PathBuf, CollectPathError> {
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Normal(component) => normalized.push(component),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(CollectPathError::OutsideRoot);
            }
        }
    }
    Ok(normalized)
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::{
        CollectPathError, ScopeChain, collect_batch_candidate_paths, collect_candidate_paths,
        project_path,
    };

    #[test]
    fn directory_candidates_are_most_specific_first() {
        assert_eq!(
            collect_candidate_paths(Path::new("docs/module"), false),
            Ok(vec![
                PathBuf::from("docs/module/.norm"),
                PathBuf::from("docs/.norm"),
                PathBuf::from(".norm"),
            ])
        );
    }

    #[test]
    fn file_candidates_begin_at_the_parent() {
        assert_eq!(
            collect_candidate_paths(Path::new("docs/module/file.txt"), true),
            Ok(vec![
                PathBuf::from("docs/module/.norm"),
                PathBuf::from("docs/.norm"),
                PathBuf::from(".norm"),
            ])
        );
    }

    #[test]
    fn root_target_has_one_candidate() {
        assert_eq!(
            collect_candidate_paths(Path::new(""), false),
            Ok(vec![PathBuf::from(".norm")])
        );
    }

    #[test]
    fn escaping_or_absolute_targets_are_rejected() {
        assert_eq!(
            collect_candidate_paths(Path::new("../outside"), false),
            Err(CollectPathError::OutsideRoot)
        );
        assert_eq!(
            collect_candidate_paths(Path::new("/outside"), false),
            Err(CollectPathError::OutsideRoot)
        );
    }

    #[test]
    fn batch_chains_normalize_then_collapse_into_the_earlier_scope() {
        let targets = [
            (Path::new("docs/module/file.txt"), true),
            (Path::new("docs/module"), false),
            (Path::new("src"), false),
            (Path::new("docs"), false),
            (Path::new("docs/./module"), false),
            (Path::new(""), false),
        ];
        assert_eq!(
            collect_batch_candidate_paths(targets),
            Ok(vec![
                ScopeChain {
                    target: PathBuf::from("docs/module"),
                    candidates: vec![
                        PathBuf::from("docs/module/.norm"),
                        PathBuf::from("docs/.norm"),
                        PathBuf::from(".norm"),
                    ],
                },
                ScopeChain {
                    target: PathBuf::from("src"),
                    candidates: vec![PathBuf::from("src/.norm"), PathBuf::from(".norm")],
                },
                ScopeChain {
                    target: PathBuf::from("docs"),
                    candidates: vec![PathBuf::from("docs/.norm"), PathBuf::from(".norm")],
                },
                ScopeChain {
                    target: PathBuf::from(""),
                    candidates: vec![PathBuf::from(".norm")],
                },
            ])
        );
    }

    #[test]
    fn batch_rejects_any_escaping_target() {
        assert_eq!(
            collect_batch_candidate_paths([(Path::new("docs"), false), (Path::new("../x"), false)]),
            Err(CollectPathError::OutsideRoot)
        );
    }

    #[test]
    fn project_paths_use_root_marker_and_portable_separators() {
        assert_eq!(project_path(Path::new("")), ".");
        assert_eq!(
            project_path(Path::new("docs/module/.norm")),
            "docs/module/.norm"
        );
    }
}
