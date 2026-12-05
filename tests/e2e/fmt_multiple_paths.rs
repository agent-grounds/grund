//! Black-box: `grund fmt` over several paths is one run over their union (§FS-fmt.1.1), grund#1500.
//! A change that touches N files formats exactly those N files in one run: an unselected dirty
//! neighbour keeps its pending rewrite, overlapping and doubly spelled paths give one row, the order
//! of the paths changes no byte, and each file gets what its own one-path run gives it
//! (§FS-fmt.7.1), but for a link to a heading another named file rewrites, which takes the anchor
//! the union leaves. Rows are spelled from the deepest common base under `--path-base=invocation`
//! and `relative_paths = false` (§FS-cli.3.4), and a path naming the config root makes the union
//! that root's run, locks included (§FS-section-lock.write.rules).
//!
//! The order of the paths changes neither the rows nor the warnings. The controls pin what stays
//! as it was: one path runs as it always ran, and every other command still refuses a second path
//! (§FS-cli.3.2).

#[path = "support/fmt_paths.rs"]
mod support;
use support::{
    Run, Tree, changed, cli_base_project, cross_refs_project, linked_heading_project, lock_project,
    notes_project,
};

const A: &str = "docs/notes/a.md";
const B: &str = "docs/notes/b.md";

/// `fmt`, the paths, then the flags.
fn fmt_args<'a>(paths: &[&'a str], flags: &[&'a str]) -> Vec<&'a str> {
    ["fmt"].iter().chain(paths).chain(flags).copied().collect()
}

/// The rows of `run` whose path is one of `files`, in printed order.
fn rows_for(run: &Run, files: &[&str]) -> String {
    run.stdout
        .lines()
        .filter(|line| {
            files
                .iter()
                .any(|file| line.starts_with(&format!("{file}:")))
        })
        .map(|line| format!("{line}\n"))
        .collect()
}

/// The issue's case: two selected dirty files beside unselected dirty ones. The preview names the
/// two and nothing else, `--write` changes exactly the files the preview named, as many lines in
/// each as it had rows (§FS-fmt.7.3), and the neighbours keep their pending rewrites.
#[test]
fn fmt_formats_the_named_files_and_leaves_an_unselected_dirty_neighbour() {
    let tree = notes_project("neighbour");
    let whole = tree.grund(&["fmt", "docs", "--check"]);
    for neighbour in ["docs/notes/c.md:", "docs/other/d.md:"] {
        assert!(
            whole.stdout.contains(neighbour),
            "{neighbour} is not dirty: {whole:?}"
        );
    }

    let check = tree.grund(&["fmt", A, B, "--check"]);
    assert_eq!(
        check,
        Run {
            code: 1,
            stdout: rows_for(&whole, &[A, B]),
            stderr: String::new()
        },
        "the preview of two named files is their rows of the one walk, and nothing else"
    );
    assert_eq!(
        tree.grund(&["fmt", A, B]),
        check,
        "no flag is --check (§FS-fmt.1)"
    );

    let before = tree.snapshot();
    let write = tree.grund(&["fmt", A, B, "--write"]);
    assert_eq!((write.code, write.stderr.as_str()), (0, ""), "{write:?}");
    assert_eq!(changed(&before, &tree.snapshot()), [A, B], "{write:?}");
    let previewed = check.row_paths();
    for (path, count) in write.written() {
        let rows = previewed.iter().filter(|row| **row == path).count();
        assert_eq!(
            count, rows,
            "{path}: written {count} lines, previewed {rows}: {write:?}"
        );
    }
    assert_eq!(
        tree.grund(&["fmt", A, B, "--check"]).code,
        0,
        "what --write left is clean"
    );
    assert_eq!(
        tree.grund(&["fmt", "docs/notes/c.md", "--check"]).code,
        1,
        "c.md still waits"
    );
}

/// §FS-fmt.7.1: with no link between them, a union writes what each file's own run writes.
#[test]
fn fmt_over_two_files_writes_what_each_files_own_run_writes() {
    let sequence = notes_project("sequence");
    for file in [A, B] {
        let run = sequence.grund(&["fmt", file, "--write"]);
        assert_eq!(run.code, 0, "{run:?}");
    }
    let union = notes_project("union");
    let run = union.grund(&["fmt", A, B, "--write"]);
    assert_eq!(run.code, 0, "{run:?}");
    assert_eq!(union.snapshot(), sequence.snapshot(), "{run:?}");
}

/// §FS-fmt.7.1's exception: the heading `FS-002-beta.md` rewrites moves its anchor, and the union
/// writes the new anchor into the file that links to it, where that file's own run writes the
/// old one. The union leaves what the whole run leaves, and `fmt --check` passes straight after.
#[test]
fn a_link_to_a_heading_another_named_file_rewrites_takes_the_anchor_the_union_leaves() {
    let (beta, notes) = ("docs/FS-002-beta.md", "docs/heading-notes.md");
    let sequence = linked_heading_project("linked-sequence");
    for file in [notes, beta] {
        assert_eq!(sequence.grund(&["fmt", file, "--write"]).code, 0);
    }
    assert_eq!(
        sequence.grund(&["fmt", "--check"]).code,
        1,
        "the fixture no longer shows the exception: one-path runs left no stale anchor"
    );
    let whole = linked_heading_project("linked-whole");
    assert_eq!(whole.grund(&["fmt", "--write"]).code, 0);

    let union = linked_heading_project("linked-union");
    let run = union.grund(&["fmt", beta, notes, "--write"]);
    assert_eq!(run.code, 0, "{run:?}");
    assert_ne!(
        union.read(notes),
        sequence.read(notes),
        "the union wrote the stale anchor"
    );
    assert_eq!(union.snapshot(), whole.snapshot(), "{run:?}");
    let check = union.grund(&["fmt", "--check"]);
    assert_eq!((check.code, check.stdout.as_str()), (0, ""), "{check:?}");
}

/// §FS-fmt.1.1: overlapping folders, a file named twice and two spellings of one file give one
/// edit and one row, the same as the folder alone, in either mode.
#[test]
fn overlapping_folders_and_duplicate_spellings_are_one_file_and_one_row() {
    let overlap = [
        "docs/notes",
        A,
        "./docs/notes/a.md",
        "docs/notes/../notes/b.md",
        A,
    ];
    let tree = notes_project("overlap");
    let folder = tree.grund(&["fmt", "docs/notes", "--check"]);
    assert_eq!(tree.grund(&fmt_args(&overlap, &["--check"])), folder);

    let alone = notes_project("overlap-folder");
    let folder = alone.grund(&["fmt", "docs/notes", "--write"]);
    let union = tree.grund(&fmt_args(&overlap, &["--write"]));
    assert_eq!(union, folder);
    assert_eq!(tree.snapshot(), alone.snapshot());
}

/// §FS-fmt.1.1: a file reached through a directory link inside the root and under its own name
/// is spelled as one walk of the root spells it, whichever name came first.
#[cfg(unix)]
#[test]
fn a_file_reached_under_two_names_is_spelled_as_one_walk_spells_it() {
    let tree = notes_project("two-names");
    tree.symlink("docs/alias", "notes");
    let walk = tree.grund(&["fmt", "docs", "--check"]);
    let row: String = walk
        .stdout
        .lines()
        .filter(|line| line.contains("/a.md:"))
        .map(|line| format!("{line}\n"))
        .collect();
    assert_eq!(
        row.lines().count(),
        1,
        "one walk gives a.md one row: {walk:?}"
    );

    for paths in [[A, "docs/alias/a.md"], ["docs/alias/a.md", A]] {
        let run = tree.grund(&["fmt", paths[0], paths[1], "--check"]);
        assert_eq!(
            run,
            Run {
                code: 1,
                stdout: row.clone(),
                stderr: String::new()
            },
            "{paths:?}"
        );
    }
}

/// §FS-fmt.1.1: rows follow the walk's order, not the paths', so reversed paths print the same
/// bytes and leave the same tree, and the rows are the one walk's rows of the named files.
#[test]
fn the_order_of_the_paths_changes_nothing() {
    let forward = ["docs/other/d.md", "src/lib.rs", B, A];
    let reverse = [A, B, "src/lib.rs", "docs/other/d.md"];
    let tree = notes_project("order");
    let whole = tree.grund(&["fmt", "--check"]);
    let expected = rows_for(&whole, &forward);
    let check = tree.grund(&fmt_args(&forward, &["--check"]));
    assert_eq!(
        check,
        Run {
            code: 1,
            stdout: expected,
            stderr: String::new()
        }
    );
    assert_eq!(tree.grund(&fmt_args(&reverse, &["--check"])), check);

    let other = notes_project("order-reverse");
    let written = tree.grund(&fmt_args(&forward, &["--write"]));
    assert_eq!(other.grund(&fmt_args(&reverse, &["--write"])), written);
    assert_eq!(tree.snapshot(), other.snapshot());
}

/// §FS-fmt.1.1: the warnings are the union's as well: a warning one path's own run prints is
/// printed once, whichever path came first. Here only `stuff`'s walk meets a `[workspace]` block
/// no enclosing workspace lists (§FS-check.3.29), and the project declares no workspace itself.
#[test]
fn the_order_of_the_paths_changes_no_warning() {
    let tree = Tree::new("order-warnings");
    let v1 = |name: &str, rest: &str| {
        format!(
            "grund_config_version = 1\nproject_name = \"{name}\"\n\n[id]\nformat = \"{{kind}}-{{slug}}\"\n{rest}"
        )
    };
    tree.write(
        "grund.toml",
        &v1("root", "\n[scan]\ninclude = [\"docs\", \"stuff\"]\n"),
    );
    tree.write("docs/FS-root.md", "# FS-root: Root\n\nRoot.\n");
    tree.write("docs/n1.md", "note $$FS-root\n");
    tree.write("stuff/n2.md", "other $$FS-root\n");
    let members = "\n[workspace]\nmembers = [\"c\"]\n\n[scan]\ninclude = [\"docs\"]\n";
    tree.write("stuff/b/grund.toml", &v1("b", members));
    tree.write("stuff/b/docs/FS-b.md", "# FS-b: B\n\nB.\n");
    tree.write("stuff/b/c/grund.toml", &v1("c", ""));
    tree.write("stuff/b/c/docs/FS-c.md", "# FS-c: C\n\nC.\n");

    let alone = tree.grund(&["fmt", "stuff", "--check"]);
    let warning = "warning: stuff/b/grund.toml:7: this [workspace] is listed by no enclosing";
    assert!(alone.stderr.starts_with(warning), "{alone:?}");
    let forward = tree.grund(&["fmt", "stuff", "docs/n1.md", "--check"]);
    assert_eq!(
        (forward.code, &forward.stderr),
        (1, &alone.stderr),
        "{forward:?}"
    );
    assert_eq!(
        tree.grund(&["fmt", "docs/n1.md", "stuff", "--check"]),
        forward
    );
}

/// §FS-fmt.1.1, §FS-fmt.2.3.2: two files each refused for a reading conflict are warned about in
/// one order, the order of their names, whichever path came first.
#[cfg(unix)]
#[test]
fn the_order_of_the_paths_changes_no_reading_refusal() {
    let tree = Tree::new("order-readings");
    tree.write(
        "grund.toml",
        "grund_config_version = 2\nproject_name = \"r\"\n[schema.sources]\n\
         languages = [\"markdown\", \"rust\"]\n[schema.kinds.FS]\nfolders = [\"docs/fs\"]\n\
         index = false\n",
    );
    tree.write("docs/fs/a.md", "# FS-a: A\n\nA.\n");
    for dir in ["x", "y"] {
        let target = format!("L{}", dir.to_uppercase());
        tree.write(&target, "plain $$FS-a\n");
        tree.write(&format!("{dir}/n.md"), "note $$FS-a\n");
        for name in ["l.md", "l.rs"] {
            tree.symlink(&format!("{dir}/{name}"), &format!("../{target}"));
        }
    }

    let forward = tree.grund(&["fmt", "x", "y", "--check"]);
    let refusal = |dir: &str| {
        format!(
            "warning: {dir}/l.md: not rewritten: {dir}/l.md and {dir}/l.rs read this file differently\n"
        )
    };
    assert_eq!(forward.stderr, refusal("x") + &refusal("y"), "{forward:?}");
    assert_eq!(tree.grund(&["fmt", "y", "x", "--check"]), forward);
}

/// §FS-fmt.requirements.fixed-point over a union.
#[test]
fn a_second_run_over_the_same_union_changes_nothing() {
    let tree = notes_project("fixed-point");
    let first = tree.grund(&["fmt", A, B, "--write"]);
    assert_eq!(first.code, 0, "{first:?}");
    let again = tree.grund(&["fmt", A, B, "--write"]);
    assert_eq!(
        again,
        Run {
            code: 0,
            stdout: "rewrote 0 lines\n".into(),
            stderr: String::new()
        }
    );
    let check = tree.grund(&["fmt", A, B, "--check"]);
    assert_eq!(
        check,
        Run {
            code: 0,
            stdout: String::new(),
            stderr: String::new()
        }
    );
}

/// grund#1500's version-1 form: three folders with `--cross-refs` are one run that writes what
/// the three runs write, and the fourth folder keeps its pending rewrites.
#[test]
fn version_one_folders_with_cross_refs_are_one_run() {
    let folders = ["docs/rules", "docs/engines", "docs/patents"];
    let sequence = cross_refs_project("cross-refs-sequence");
    for folder in folders {
        assert_eq!(
            sequence
                .grund(&["fmt", folder, "--write", "--cross-refs"])
                .code,
            0
        );
    }
    let union = cross_refs_project("cross-refs-union");
    let before = union.snapshot();
    let run = union.grund(&fmt_args(&folders, &["--write", "--cross-refs"]));
    assert_eq!(run.code, 0, "{run:?}");
    assert_eq!(union.snapshot(), sequence.snapshot(), "{run:?}");
    let left = changed(&before, &union.snapshot());
    assert!(
        !left.iter().any(|path| path.starts_with("docs/other/")),
        "{left:?}"
    );
}

/// §FS-cli.3.4, §FS-config.3.6.1: with several paths the invocation base is the deepest
/// directory holding every path's one-path base, `docs` for `docs/notes` and `docs/other`.
#[test]
fn fmt_rows_over_several_paths_are_spelled_from_their_deepest_common_base() {
    let pair = [A, "docs/other/d.md"];
    let flag = notes_project("base-flag");
    let expected = (1, vec!["notes/a.md".to_owned(), "other/d.md".to_owned()]);
    let run = flag.grund(&fmt_args(&pair, &["--check", "--path-base=invocation"]));
    assert_eq!((run.code, run.row_paths()), expected, "{run:?}");

    let key = cli_base_project("base-key");
    let run = key.grund(&fmt_args(&pair, &["--check"]));
    assert_eq!((run.code, run.row_paths()), expected, "{run:?}");
}

/// The control of the test above, true today: one path keeps its own base.
#[test]
fn fmt_rows_over_one_path_are_spelled_from_its_own_base() {
    let flag = notes_project("base-flag-one");
    let run = flag.grund(&["fmt", A, "--check", "--path-base=invocation"]);
    assert_eq!(
        (run.code, run.row_paths()),
        (1, vec!["a.md".to_owned()]),
        "{run:?}"
    );
    let key = cli_base_project("base-key-one");
    let run = key.grund(&["fmt", A, "--check"]);
    assert_eq!(
        (run.code, run.row_paths()),
        (1, vec!["a.md".to_owned()]),
        "{run:?}"
    );
}

/// §FS-fmt.1.1, §FS-section-lock.write.rules: a path naming the config root makes the union that
/// root's run, locks included, in either order; narrower paths that cover every scanned file
/// still leave the lock alone.
#[test]
fn a_path_naming_the_config_root_makes_the_union_that_roots_run() {
    let lock = ".grund/sections/FS-login.lock";
    let root = lock_project("root-run");
    let whole = root.grund(&["fmt", "--write"]);
    assert!(
        root.snapshot().contains_key(lock),
        "the root run wrote no lock: {whole:?}"
    );

    for (slot, paths) in [
        ("root-first", [".", "docs/use.md"]),
        ("root-last", ["docs/use.md", "."]),
    ] {
        let tree = lock_project(slot);
        assert_eq!(
            tree.grund(&fmt_args(&paths, &["--write"])),
            whole,
            "{paths:?}"
        );
        assert_eq!(tree.snapshot(), root.snapshot(), "{paths:?}");
    }

    let narrow = lock_project("narrow");
    let paths = ["docs/use.md", "docs/notes.md", "docs/functional-spec"];
    let run = narrow.grund(&fmt_args(&paths, &["--write"]));
    assert_eq!(run.code, 0, "{run:?}");
    assert!(
        !narrow.snapshot().contains_key(lock),
        "narrower paths wrote the lock: {run:?}"
    );
    assert_ne!(
        narrow.read("docs/notes.md"),
        lock_project("fresh").read("docs/notes.md")
    );
}

/// §FS-cli.3.2, a control true today: every other command keeps its second-path error.
#[test]
fn every_other_command_keeps_its_second_path_error() {
    let tree = notes_project("other-commands");
    for command in ["check", "list", "cover"] {
        let run = tree.grund(&[command, "docs/notes", "docs/other"]);
        let stderr = format!("error: {command} takes at most one path argument\n");
        assert_eq!(
            run,
            Run {
                code: 2,
                stdout: String::new(),
                stderr
            },
            "{command}"
        );
    }
}
