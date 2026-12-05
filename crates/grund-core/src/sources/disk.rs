//! The disk backend of the sources component (§AR-system.2.13): every read,
//! listing and probe of a path the engine makes, each read reported to the
//! run's input observer before it is made (§FS-check.6.1, §AR-bindings.3).
//! Nothing here knows of buffers; `Sources` puts them in front of it.

use std::io::{Error, ErrorKind};
use std::path::{Path, PathBuf};

use super::observe::{observe_input, record_test_file_read};

/// The file's bytes as text, observed first (§FS-check.6.1).
pub(crate) fn input_read_to_string(path: impl AsRef<Path>) -> std::io::Result<String> {
    if !observe_input(path.as_ref(), false) {
        return Err(std::io::Error::other("watch input coverage failed"));
    }
    // §AR-resolver.3.5: an attempt is a read, whether or not it then fails.
    record_test_file_read(path.as_ref());
    std::fs::read_to_string(path)
}

/// The directory's entries, observed first, the tree under it included
/// (§FS-check.6.1).
pub(crate) fn input_read_dir(path: impl AsRef<Path>) -> std::io::Result<std::fs::ReadDir> {
    if !observe_input(path.as_ref(), true) {
        return Err(std::io::Error::other("watch input coverage failed"));
    }
    std::fs::read_dir(path)
}

/// Whether anything is at `path`, a dangling link included, without following
/// it: the probe the read predicate asks before it lets the walker answer
/// (§AR-scanner.1.13).
pub(crate) fn path_is_entry(path: impl AsRef<Path>) -> bool {
    std::fs::symlink_metadata(path).is_ok()
}

/// Whether `path` is itself a symbolic link (§AR-scanner.1.9).
pub(crate) fn path_is_symlink(path: impl AsRef<Path>) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|meta| meta.is_symlink())
}

/// Whether the directory holding `path` has a file of that name to read, found by the name's
/// own lookup: a regular file, links followed, or a name whose lstat succeeds but whose target
/// does not resolve, which is read so it fails at the name itself
/// (§FS-declarations.e2e-case.id, §FS-declarations.e2e-case.failure). Any other lookup failure,
/// the directory holding the name unsearchable among them, is not found here: that failure is
/// the directory's.
pub(crate) fn path_holds_file(path: impl AsRef<Path>) -> bool {
    let path = path.as_ref();
    match std::fs::metadata(path) {
        Ok(meta) => meta.is_file(),
        Err(_) => std::fs::symlink_metadata(path).is_ok(),
    }
}

/// Whether `path` is a directory, links followed.
pub(crate) fn path_is_dir(path: impl AsRef<Path>) -> bool {
    path.as_ref().is_dir()
}

/// What resolving `path` meets, links followed: the one classifier of a link's
/// resolution the walk and the explicit path both ask (§FS-scan.scope.links.owed).
/// A loop is told apart from every other failure because the filesystem says what went
/// wrong: the target is not missing, resolving it never arrives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Resolution {
    /// The path resolves to a directory.
    Directory,
    /// The path resolves to something that is not a directory.
    NotDirectory,
    /// Resolving the path loops: a self-link, a cycle of links (§FS-scan.scope.links.owed).
    Loop,
    /// Resolving the path failed another way, a missing target among them.
    Unresolved(ErrorKind),
}

/// How resolving `path` ends, links followed (§FS-scan.scope.links.owed).
pub(crate) fn path_resolution(path: impl AsRef<Path>) -> Resolution {
    match std::fs::metadata(path) {
        Ok(meta) if meta.is_dir() => Resolution::Directory,
        Ok(_) => Resolution::NotDirectory,
        Err(error) => error_resolution(&error),
    }
}

/// How a failed resolution ended, by its error (§FS-scan.scope.links.owed).
///
/// The kind the standard library gives ELOOP, `FilesystemLoop`, cannot be named on stable
/// Rust (`io_error_more`, rust-lang/rust#86442), though every error carries it; its derived
/// name is what tells it, on every platform the library maps a loop to it.
// Switch to `ErrorKind::FilesystemLoop` once it is stable; `classifies_*` below fail on a rename.
pub(crate) fn error_resolution(error: &Error) -> Resolution {
    let kind = error.kind();
    if format!("{kind:?}") == "FilesystemLoop" {
        Resolution::Loop
    } else {
        Resolution::Unresolved(kind)
    }
}

/// Whether `path` is a file, links followed.
pub(crate) fn path_is_file(path: impl AsRef<Path>) -> bool {
    path.as_ref().is_file()
}

/// Whether `path` names something, links followed.
pub(crate) fn path_exists(path: impl AsRef<Path>) -> bool {
    path.as_ref().exists()
}

/// Whether `path` names something, links followed, as far as the lookup can tell
/// (§FS-scan.scope.homes.lookup): `Ok(false)` only where it says not found, a component above
/// is a regular file, or the name is one the file system cannot hold. Any other failure says
/// nothing either way, so it is the `Err`.
pub(crate) fn path_lookup(path: impl AsRef<Path>) -> std::io::Result<bool> {
    match std::fs::metadata(path) {
        Ok(_) => Ok(true),
        Err(error)
            if matches!(
                error.kind(),
                ErrorKind::NotFound | ErrorKind::NotADirectory | ErrorKind::InvalidFilename
            ) =>
        {
            Ok(false)
        }
        Err(error) => Err(error),
    }
}

/// The one refusal of a path that names nothing (§FS-scan.scope.homes.lookup): its
/// [`path_lookup`] says not found, a file on the way, or a name the file system cannot hold. A
/// lookup that fails any other way, for permission among them, is no missing path and passes.
/// `open()` asks it of every scanning run's path once discovery has answered, marked or not
/// (§FS-scan.scope.homes.lookup), and the walk of a marked path asks it again.
pub(crate) fn refuse_missing_path(path: &Path) -> anyhow::Result<()> {
    match path_lookup(path) {
        Ok(false) => Err(anyhow::anyhow!("path does not exist: {}", path.display())),
        _ => Ok(()),
    }
}

/// Whether a failed lookup was refused for lack of permission, the one failure that says the
/// path may well be there (§FS-scan.scope.links.owed). Every caller asks this one question,
/// so every other failure, a loop among them, keeps the route it had.
pub(crate) fn lookup_refused(error: &Error) -> bool {
    error.kind() == ErrorKind::PermissionDenied
}

/// The file's bytes as the disk holds them: what a writer reads of the file it
/// replaces and of the tree it writes into, which no run observes (§FS-fetch.4).
pub(crate) fn read_bytes(path: impl AsRef<Path>) -> std::io::Result<Vec<u8>> {
    std::fs::read(path)
}

/// A repository's bookkeeping file, unobserved: git's own metadata is not an
/// input of the run (§FS-check.6.1), only the ignore rules it locates are.
pub(crate) fn read_git_metadata(path: &Path) -> std::io::Result<String> {
    std::fs::read_to_string(path)
}

/// The path with every link resolved, as the disk answers it: the physical
/// identity a reader compares locations by (§FS-scan.identity.buffers).
pub(crate) fn canonical_path(path: impl AsRef<Path>) -> std::io::Result<PathBuf> {
    #[cfg(test)]
    super::realpath_count::note_realpath();
    std::fs::canonicalize(path)
}

/// Opens what `path` names for reading, links followed, and closes it again: the
/// open the walker makes of a directory link's target for its loop check, asked
/// again of the link that open failed on (§AR-scanner.1.9). Nothing is read.
pub(crate) fn open_for_reading(path: impl AsRef<Path>) -> std::io::Result<()> {
    std::fs::File::open(path).map(drop)
}

/// What the disk says of the entry at `path`, links followed.
pub(crate) fn path_metadata(path: impl AsRef<Path>) -> std::io::Result<std::fs::Metadata> {
    std::fs::metadata(path)
}

/// What the disk says of the entry at `path` itself, a link not followed.
pub(crate) fn link_metadata(path: impl AsRef<Path>) -> std::io::Result<std::fs::Metadata> {
    std::fs::symlink_metadata(path)
}

/// The target a symbolic link at `path` names, as written.
pub(crate) fn read_link(path: impl AsRef<Path>) -> std::io::Result<PathBuf> {
    std::fs::read_link(path)
}

/// Whether an entry's type, as a listing or a link's metadata reports it, is a
/// regular file.
pub(crate) fn is_regular_file(file_type: std::fs::FileType) -> bool {
    file_type.is_file()
}

/// Whether an entry's type, as a listing reports it, is a directory.
pub(crate) fn is_directory(file_type: std::fs::FileType) -> bool {
    file_type.is_dir()
}

/// One I/O kind, one reason without an OS number (§FS-check.2.4.1): the scan's and
/// config load's, which names a value home's failed lookup by it (§FS-fetch.4.3).
/// Decode and input-observation failures use I/O errors to carry non-I/O
/// descriptions; keep those details. Borrow the error so its original source
/// and OS number remain available to callers that publish raw causes.
pub(crate) fn io_reason(error: &Error) -> String {
    match error.kind() {
        ErrorKind::InvalidData | ErrorKind::Other if error.raw_os_error().is_none() => {
            error.to_string()
        }
        kind => Error::from(kind).to_string(),
    }
}

/// The classifier itself tells a loop from a missing target (§FS-scan.scope.links.owed), so a
/// toolchain that renames the loop's kind fails here rather than only in the walk's tests.
#[cfg(all(test, unix))]
mod tests {
    use super::{Resolution, path_resolution};
    use std::io::ErrorKind;

    #[test]
    fn classifies_a_self_link_as_a_loop_and_a_dangling_link_as_missing() {
        let root =
            std::env::temp_dir().join(format!("grund-1331-resolution-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        std::os::unix::fs::symlink("self", root.join("self")).unwrap();
        std::os::unix::fs::symlink("nowhere", root.join("dangling")).unwrap();
        let looping = path_resolution(root.join("self"));
        let dangling = path_resolution(root.join("dangling"));
        let directory = path_resolution(&root);
        std::fs::remove_dir_all(&root).unwrap();
        assert_eq!(looping, Resolution::Loop);
        assert_eq!(dangling, Resolution::Unresolved(ErrorKind::NotFound));
        assert_eq!(directory, Resolution::Directory);
    }
}
