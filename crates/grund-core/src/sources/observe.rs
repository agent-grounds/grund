//! Effective checking inputs, reported before reads
//! (§FS-check.6.1). No watcher, process, or stream lives in the engine.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Data-only subscription intent. Exact paths also need replacement anchors;
/// trees include ignored descendants (§AR-bindings.3, §FS-check.6.1).
#[doc(hidden)]
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct CheckInput {
    pub path: PathBuf,
    pub recursive: bool,
}

#[doc(hidden)]
pub type CheckInputObserver = Arc<dyn Fn(CheckInput) -> bool + Send + Sync>;

thread_local! {
    static OBSERVER: RefCell<Option<CheckInputObserver>> = const { RefCell::new(None) };
}

/// Scope the inventory to one synchronous check. Rayon receives the same
/// observer explicitly; nested calls restore their caller (§AR-bindings.3).
#[doc(hidden)]
pub fn with_check_input_observer<T>(
    observer: Option<CheckInputObserver>,
    run: impl FnOnce() -> T,
) -> T {
    struct Restore(Option<CheckInputObserver>);
    impl Drop for Restore {
        fn drop(&mut self) {
            OBSERVER.with(|slot| *slot.borrow_mut() = self.0.take());
        }
    }
    let _restore = Restore(OBSERVER.with(|slot| slot.replace(observer)));
    run()
}

pub(crate) fn check_input_observer() -> Option<CheckInputObserver> {
    OBSERVER.with(|slot| slot.borrow().clone())
}

/// Observe lexical paths and followed targets before content reads. Broken
/// links retain their intended target for repair (§FS-check.6.1).
pub(crate) fn observe_input(path: &Path, recursive: bool) -> bool {
    let Some(observer) = check_input_observer() else {
        return true;
    };
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir().unwrap_or_default().join(path)
    };
    let absolute = crate::model::normalize_path_lexically(&absolute);
    let mut cursor = absolute;
    let mut seen = std::collections::BTreeSet::new();
    // §FS-check.6.1: intermediate links can be replaced independently too.
    while seen.insert(cursor.clone()) {
        if !observer(CheckInput {
            path: cursor.clone(),
            recursive,
        }) {
            return false;
        }
        if let Ok(target) = std::fs::read_link(&cursor) {
            cursor = if target.is_absolute() {
                target
            } else {
                cursor.parent().unwrap_or(Path::new("/")).join(target)
            };
            cursor = crate::model::normalize_path_lexically(&cursor);
            continue;
        }
        if let Ok(target) = std::fs::canonicalize(&cursor) {
            if target != cursor
                && !observer(CheckInput {
                    path: target,
                    recursive,
                })
            {
                return false;
            }
        }
        break;
    }
    true
}

/// Test-only observation seam for §AR-resolver.3: an opted-in black-box test
/// can count public CLI loader entries without changing the loader's result.
/// It writes the disk, so it lives with the component that touches it
/// (§AR-system.2.13).
#[cfg(feature = "test-workspace-load-count")]
pub(crate) fn record_test_workspace_load() {
    use std::io::Write;

    let Some(path) = std::env::var_os("GRUND_TEST_WORKSPACE_LOAD_LOG") else {
        return;
    };
    let mut log = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .expect("open GRUND_TEST_WORKSPACE_LOAD_LOG");
    writeln!(log, "load").expect("write GRUND_TEST_WORKSPACE_LOAD_LOG");
}

#[cfg(not(feature = "test-workspace-load-count"))]
pub(crate) fn record_test_workspace_load() {}

/// Test-only observation seam for §AR-resolver.3.1.1: an opted-in black-box test
/// counts every configuration resolution, each entry of `open()`, which a loader
/// makes once and a hint built by resolving again makes a second time. Its own
/// log, so a reader of the load log above counts what it always did (§AR-ci.3.3).
#[cfg(feature = "test-workspace-load-count")]
pub(crate) fn record_test_config_resolution() {
    use std::io::Write;

    let Some(path) = std::env::var_os("GRUND_TEST_CONFIG_RESOLUTION_LOG") else {
        return;
    };
    let mut log = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .expect("open GRUND_TEST_CONFIG_RESOLUTION_LOG");
    writeln!(log, "resolution").expect("write GRUND_TEST_CONFIG_RESOLUTION_LOG");
}

#[cfg(not(feature = "test-workspace-load-count"))]
pub(crate) fn record_test_config_resolution() {}

/// Test-only observation seam for §AR-resolver.3.5: an opted-in black-box test
/// counts the files a run reads, each observed read of a file's text appending its
/// path as given and a newline to `GRUND_TEST_FILE_READ_LOG`, so a run over several
/// paths can be held to one project read (§AR-ci.3.3). The line is one buffer and
/// one append-mode write, so the scan's threads never interleave two lines.
#[cfg(feature = "test-workspace-load-count")]
pub(crate) fn record_test_file_read(path: &Path) {
    if let Some(log) = std::env::var_os("GRUND_TEST_FILE_READ_LOG") {
        append_read_line(Path::new(&log), path);
    }
}

#[cfg(not(feature = "test-workspace-load-count"))]
pub(crate) fn record_test_file_read(_path: &Path) {}

/// One whole line naming `path` appended to `log` (§AR-resolver.3.5): formatted first,
/// then written with one `write_all` to a file opened for append.
#[cfg(any(test, feature = "test-workspace-load-count"))]
fn append_read_line(log: &Path, path: &Path) {
    use std::io::Write;

    let line = format!("{}\n", path.to_string_lossy());
    let mut log = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log)
        .expect("open GRUND_TEST_FILE_READ_LOG");
    log.write_all(line.as_bytes())
        .expect("write GRUND_TEST_FILE_READ_LOG");
}

#[cfg(test)]
mod read_log_tests {
    use super::append_read_line;
    use std::path::PathBuf;

    /// §AR-resolver.3.5: concurrent readers each leave one whole line, never a torn one.
    #[test]
    fn concurrent_reads_each_append_one_whole_line() {
        let root = crate::testing::test_root("read-log-whole-lines");
        let log = root.join("reads.log");
        let names: Vec<PathBuf> = (0..16)
            .map(|thread| PathBuf::from(format!("docs/{}/note-{thread}.md", "x".repeat(300))))
            .collect();
        std::thread::scope(|scope| {
            for name in &names {
                let log = &log;
                scope.spawn(move || {
                    for _ in 0..50 {
                        append_read_line(log, name);
                    }
                });
            }
        });
        let text = std::fs::read_to_string(&log).expect("read log");
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 16 * 50);
        for name in &names {
            let line = name.to_string_lossy();
            assert_eq!(lines.iter().filter(|it| **it == line).count(), 50, "{line}");
        }
    }
}
