//! Which context each of several `fmt` paths discovers, and the refusal when two differ
//! (§FS-cli.3.2, §FS-fmt.1.1, §AR-resolver.3.5).

use std::path::{Path, PathBuf};

use super::{PathContext, open_paths, refuse_two_contexts, spelled_root};
use crate::config::{Invocation, Selection};
use crate::testing::{test_root, write};

fn at(root: &str) -> PathContext {
    PathContext {
        root: Some(PathBuf::from(root)),
        workspace_wide: false,
    }
}

fn none() -> PathContext {
    PathContext {
        root: None,
        workspace_wide: false,
    }
}

fn paths(spelled: &[&str]) -> Vec<PathBuf> {
    spelled.iter().map(PathBuf::from).collect()
}

/// §FS-cli.3.2: the line names the first path and the first later one whose context
/// differs, each as written, and every agreeing union passes.
#[test]
fn the_first_path_is_paired_with_the_first_later_path_that_differs() {
    let cwd = Path::new("/w");
    let given = paths(&["docs/a.md", "docs/b.md", "apps/web/x.md", "apps/api/y.md"]);
    let contexts = [at("/w"), at("/w"), at("/w/apps/web"), at("/w/apps/api")];
    let error = refuse_two_contexts(&given, &contexts, cwd).expect_err("two contexts");
    assert_eq!(
        error.to_string(),
        "fmt paths must discover one project: docs/a.md discovers . but apps/web/x.md \
         discovers apps/web; run fmt once per project"
    );
    refuse_two_contexts(&given[..2], &contexts[..2], cwd).expect("one context");
}

/// §FS-cli.3.2: the same root read workspace-wide and member-local is two contexts.
#[test]
fn the_same_root_read_two_ways_is_two_contexts() {
    let wide = PathContext {
        root: Some(PathBuf::from("/w")),
        workspace_wide: true,
    };
    let given = paths(&["a.md", "b.md"]);
    assert!(refuse_two_contexts(&given, &[wide, at("/w")], Path::new("/w")).is_err());
}

/// §FS-cli.3.2: roots spelled from the working directory: `.` for it, `..` above it,
/// `/` between components, and `no config` for a path no config covers.
#[test]
fn roots_are_spelled_from_the_working_directory() {
    let cwd = Path::new("/w/apps/api");
    assert_eq!(spelled_root(cwd, &at("/w/apps/api")), ".");
    assert_eq!(spelled_root(cwd, &at("/w/apps/web")), "../web");
    assert_eq!(spelled_root(cwd, &at("/w")), "../..");
    assert_eq!(spelled_root(cwd, &at("/w/apps/api/sub/deep")), "sub/deep");
    assert_eq!(spelled_root(cwd, &none()), "no config");
}

fn invocation(path: &Path) -> Invocation {
    Invocation::new(path, true, Selection::Project).classify(false)
}

/// §FS-cli.3.2: existence is asked first, in the order given, so the first missing path
/// is the refusal even where an earlier pair discovers two projects.
#[test]
fn the_first_missing_path_wins_over_two_contexts() {
    let root = test_root("fmt-paths-missing-first");
    for project in ["one", "two"] {
        write(
            &root.join(project).join("grund.toml"),
            "grund_config_version = 1\n",
        );
        write(&root.join(project).join("docs/a.md"), "# A\n");
    }
    let (one, two) = (root.join("one/docs/a.md"), root.join("two/docs/a.md"));
    let (gone, later) = (root.join("one/docs/gone.md"), root.join("two/docs/gone.md"));
    let refusal = |given: &[PathBuf]| match open_paths(given, invocation) {
        Ok(_) => panic!("{given:?} opened"),
        Err(error) => error.to_string(),
    };
    let missing = |path: &Path| format!("path does not exist: {}", path.display());
    assert_eq!(
        refusal(&[one.clone(), two.clone(), gone.clone()]),
        missing(&gone)
    );
    assert_eq!(refusal(&[gone.clone(), later.clone()]), missing(&gone));
    assert_eq!(refusal(&[later.clone(), gone]), missing(&later));
    assert!(refusal(&[one.clone(), two]).starts_with("fmt paths must discover one project: "));
    let Ok(config) = open_paths(&[one, root.join("one/docs")], invocation) else {
        panic!("one project refused");
    };
    assert_eq!(
        config.root,
        std::fs::canonicalize(root.join("one")).expect("root")
    );
}
