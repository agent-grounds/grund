//! The report base of one run over several paths (§FS-cli.3.4): each path's one-path
//! base, reduced to the deepest directory that contains every one of them.

use std::path::{Path, PathBuf};

use super::discovery::{discovery_start, run_cli_base};

/// The CLI base of one `fmt` run over `paths`, rooted at `root` (§FS-cli.3.4): the
/// deepest directory containing the base each path's own run would spell from, so
/// one path gives its own base and the base only spells, never widens, what is
/// written.
pub(crate) fn paths_cli_base(paths: &[PathBuf], root: &Path) -> PathBuf {
    deepest_common_dir(
        paths
            .iter()
            .map(|path| run_cli_base(path, &discovery_start(path), root)),
    )
}

/// The deepest directory containing every one of `bases` (§FS-cli.3.4), compared
/// component by component; one base is its own answer.
pub(crate) fn deepest_common_dir(bases: impl IntoIterator<Item = PathBuf>) -> PathBuf {
    let mut bases = bases.into_iter();
    let Some(first) = bases.next() else {
        return PathBuf::new();
    };
    bases.fold(first, |common, base| {
        common
            .components()
            .zip(base.components())
            .take_while(|(ours, theirs)| ours == theirs)
            .map(|(ours, _)| ours)
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use super::deepest_common_dir;
    use std::path::PathBuf;

    fn common(bases: &[&str]) -> PathBuf {
        deepest_common_dir(bases.iter().map(PathBuf::from))
    }

    /// §FS-cli.3.4: one path's base is its own; siblings give their parent; a directory
    /// and a directory inside it give the outer one.
    #[test]
    fn several_bases_reduce_to_the_deepest_directory_holding_them_all() {
        assert_eq!(common(&["/r/docs/notes"]), PathBuf::from("/r/docs/notes"));
        assert_eq!(
            common(&["/r/docs/notes", "/r/docs/other"]),
            PathBuf::from("/r/docs")
        );
        assert_eq!(
            common(&["/r/docs/notes", "/r/docs"]),
            PathBuf::from("/r/docs")
        );
        assert_eq!(
            common(&["/r/docs", "/r/docs/notes"]),
            PathBuf::from("/r/docs")
        );
        assert_eq!(common(&["/r/docs/a", "/r/src"]), PathBuf::from("/r"));
        assert_eq!(
            common(&["/r/docs/notes", "/r/docs/notes-old"]),
            PathBuf::from("/r/docs")
        );
    }
}
