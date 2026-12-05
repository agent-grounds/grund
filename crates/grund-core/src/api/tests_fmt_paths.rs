//! `FmtOpts.paths` through the public API (§FS-fmt.1.1): an empty list keeps `path` and
//! `path_provided`, a non-empty one replaces both, and several paths are one run.

use super::*;
use crate::testing::{test_root, write};

fn project(name: &str) -> crate::testing::TemporaryRoot {
    let root = test_root(name);
    write(
        &root.join("grund.toml"),
        "grund_config_version = 1\n\n[scan]\ninclude = [\"docs\"]\n",
    );
    write(
        &root.join("docs/FS-001-item.md"),
        "# FS-001-item: Item\n\nBody.\n",
    );
    for note in ["a", "b", "c"] {
        write(
            &root.join(format!("docs/notes/{note}.md")),
            &format!("# {note}\n\nSee $$FS-001-item.\n"),
        );
    }
    root
}

fn changed(output: &FmtOutput) -> Vec<String> {
    output
        .changes
        .iter()
        .map(|change| change.path.clone())
        .collect()
}

/// §FS-fmt.1.1: with `paths` empty the run is `path`'s, exactly; with one entry it is that
/// path's run, whatever `path` says; with several it covers their union and nothing else.
#[test]
fn paths_replace_path_only_when_given() {
    let root = project("fmt-paths-precedence");
    let a = root.join("docs/notes/a.md");
    let by_path = format_references(FmtOpts {
        path: a.clone(),
        path_provided: true,
        ..FmtOpts::default()
    })
    .expect("path run");
    assert_eq!(changed(&by_path), ["docs/notes/a.md"]);

    let by_paths = format_references(FmtOpts {
        path: root.join("does/not/exist"),
        path_provided: true,
        paths: vec![a.clone()],
        ..FmtOpts::default()
    })
    .expect("paths run ignores path");
    assert_eq!(by_paths, by_path);

    let union = format_references(FmtOpts {
        path: root.join("does/not/exist"),
        paths: vec![root.join("docs/notes/c.md"), a],
        ..FmtOpts::default()
    })
    .expect("union");
    assert_eq!(changed(&union), ["docs/notes/a.md", "docs/notes/c.md"]);
}
