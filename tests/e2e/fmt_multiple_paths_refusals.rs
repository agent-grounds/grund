//! Black-box: what refuses a `grund fmt` run over several paths, and that a refusal anywhere in
//! the union writes nothing (§FS-fmt.1.1, §FS-fmt.3.2), grund#1500. Paths that discover two
//! contexts are refused with the line of §FS-cli.3.2, naming the first path and the first later
//! one that differs, each root spelled from the working directory; a path that names nothing is
//! refused as `path does not exist` before any context is compared, in the order given; and a
//! missing path, an incomplete project, a conflict block, or a source file named beside Markdown
//! in a project whose declaration set is incomplete leaves every earlier file untouched
//! (§FS-fmt.7.1, §FS-fmt.7.4).
//!
//! Every test here is marked `red until #1500`: today each run fails on the refusal the issue
//! reports, `error: fmt takes at most one path argument`, exit `2`, before any of these checks.

#[path = "support/fmt_paths.rs"]
mod support;
use support::{Run, configless_beside_configured, notes_project, workspace};

/// A refused run: exit `2`, nothing on stdout, exactly `stderr` on stderr.
fn refused(stderr: String) -> Run {
    Run {
        code: 2,
        stdout: String::new(),
        stderr,
    }
}

fn mismatch(first: &str, first_root: &str, later: &str, later_root: &str) -> Run {
    refused(format!(
        "error: fmt paths must discover one project: {first} discovers {first_root} but \
         {later} discovers {later_root}; run fmt once per project\n"
    ))
}

fn missing(path: &str) -> Run {
    refused(format!("error: path does not exist: {path}\n"))
}

/// §FS-cli.3.2: two members, the root's own area beside a member, and the root beside a member
/// file are each two contexts; the line names both roots and the run writes nothing. From inside
/// a member the roots are spelled from there, `..` included, and the line names the first path
/// and the first later one whose context differs, not the last.
#[test]
#[ignore = "red until #1500 grund fmt takes several paths; implement removes this"]
fn fmt_paths_that_discover_two_contexts_are_refused_naming_both_roots() {
    let (api, web) = ("apps/api/docs/a.md", "apps/web/docs/b.md");
    let tree = workspace("contexts");
    let before = tree.snapshot();
    let cases: [(&str, &[&str], Run); 5] = [
        (".", &[api, web], mismatch(api, "apps/api", web, "apps/web")),
        (
            ".",
            &["docs/index.md", api],
            mismatch("docs/index.md", ".", api, "apps/api"),
        ),
        (".", &[".", api], mismatch(".", ".", api, "apps/api")),
        ("apps/api", &["docs/a.md", "../web/docs/b.md"], {
            mismatch("docs/a.md", ".", "../web/docs/b.md", "../web")
        }),
        (".", &["docs/index.md", "docs/FS-001-root.md", web, api], {
            mismatch("docs/index.md", ".", web, "apps/web")
        }),
    ];
    for (dir, paths, expected) in cases {
        let args: Vec<&str> = ["fmt"]
            .iter()
            .chain(paths)
            .chain(&["--write"])
            .copied()
            .collect();
        assert_eq!(tree.grund_in(dir, &args), expected, "from {dir}: {paths:?}");
        assert_eq!(tree.snapshot(), before, "from {dir}: {paths:?} wrote");
    }
}

/// §FS-cli.3.2: a path no config covers `discovers no config`, which is not the context of a
/// path that finds one, in either order.
#[test]
#[ignore = "red until #1500 grund fmt takes several paths; implement removes this"]
fn a_path_that_finds_no_config_is_refused_beside_one_that_does() {
    let tree = configless_beside_configured("configless");
    let before = tree.snapshot();
    let (proj, loose) = ("proj/docs/notes/a.md", "loose/x.md");
    let run = tree.grund(&["fmt", proj, loose, "--write"]);
    assert_eq!(run, mismatch(proj, "proj", loose, "no config"));
    let run = tree.grund(&["fmt", loose, proj, "--write"]);
    assert_eq!(run, mismatch(loose, "no config", proj, "proj"));
    assert_eq!(tree.snapshot(), before);
}

/// §FS-cli.3.2: existence is checked first, path by path in the order given, so a mistyped
/// member directory — which would climb to the workspace root and discover `.` — is reported as
/// missing, and so is a missing path after two paths that do differ.
#[test]
#[ignore = "red until #1500 grund fmt takes several paths; implement removes this"]
fn a_mistyped_path_is_refused_as_missing_before_contexts_are_compared() {
    let (api, web) = ("apps/api/docs/a.md", "apps/web/docs/b.md");
    let tree = workspace("mistyped");
    let before = tree.snapshot();
    let cases: [(&[&str], Run); 3] = [
        (
            &[api, "apps/apii/docs/a.md"],
            missing("apps/apii/docs/a.md"),
        ),
        (&[api, web, "nope.md"], missing("nope.md")),
        (
            &["apps/apii/x.md", "apps/api/docs/gone.md"],
            missing("apps/apii/x.md"),
        ),
    ];
    for (paths, expected) in cases {
        let args: Vec<&str> = ["fmt"]
            .iter()
            .chain(paths)
            .chain(&["--write"])
            .copied()
            .collect();
        assert_eq!(tree.grund(&args), expected, "{paths:?}");
        assert_eq!(tree.snapshot(), before, "{paths:?} wrote");
    }
}

/// §FS-fmt.3.2: a later path that names nothing, and a conflict block in a declaration the union
/// resolves against, each refuse the whole union, so the earlier file is untouched. The conflict
/// refusal is the one the first file's own run prints (§FS-fmt.7.2).
#[test]
#[ignore = "red until #1500 grund fmt takes several paths; implement removes this"]
fn a_later_missing_path_or_a_conflict_leaves_every_earlier_file_untouched() {
    let tree = notes_project("later-missing");
    let before = tree.snapshot();
    let run = tree.grund(&["fmt", "docs/notes/a.md", "docs/notes/gone.md", "--write"]);
    assert_eq!(run, missing("docs/notes/gone.md"));
    assert_eq!(tree.snapshot(), before);

    let tree = notes_project("conflict");
    tree.write(
        "docs/fs/FS-item-3.md",
        "# FS-item-3: Item 3\n\n<<<<<<< HEAD\nOurs.\n=======\nTheirs.\n>>>>>>> other\n",
    );
    let before = tree.snapshot();
    let alone = tree.grund(&["fmt", "docs/notes/a.md", "--write"]);
    assert_eq!(
        alone.code, 2,
        "the fixture's conflict no longer refuses: {alone:?}"
    );
    let run = tree.grund(&["fmt", "docs/notes/a.md", "docs/notes/b.md", "--write"]);
    assert_eq!(run, refused(alone.stderr));
    assert_eq!(tree.snapshot(), before);
}

/// §FS-fmt.3.2, §FS-fmt.7.1: in a project whose scan meets an unreadable path, a union holding
/// Markdown is refused whole, with the lines the Markdown file's own run prints. A Rust file named
/// beside it is refused with it, in either order, though its own run rewrites it.
#[cfg(unix)]
#[test]
#[ignore = "red until #1500 grund fmt takes several paths; implement removes this"]
fn an_incomplete_project_refuses_the_whole_union_a_source_file_included() {
    let tree = notes_project("incomplete");
    tree.symlink("docs/fs/FS-item-9.md", "nowhere-at-all");
    let before = tree.snapshot();
    let alone = tree.grund(&["fmt", "docs/notes/a.md", "--write"]);
    assert_eq!(
        alone.code, 2,
        "the fixture's broken link no longer refuses: {alone:?}"
    );
    let source = tree.grund(&["fmt", "src/lib.rs", "--check"]);
    assert_eq!(
        source.code, 1,
        "src/lib.rs alone no longer takes the partial path: {source:?}"
    );

    let unions: [&[&str]; 3] = [
        &["docs/notes/a.md", "docs/notes/b.md"],
        &["src/lib.rs", "docs/notes/a.md"],
        &["docs/notes/a.md", "src/lib.rs"],
    ];
    for paths in unions {
        let args: Vec<&str> = ["fmt"]
            .iter()
            .chain(paths)
            .chain(&["--write"])
            .copied()
            .collect();
        assert_eq!(
            tree.grund(&args),
            refused(alone.stderr.clone()),
            "{paths:?}"
        );
        assert_eq!(tree.snapshot(), before, "{paths:?} wrote");
    }
}
