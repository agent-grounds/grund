//! Every `list --size --format json` row carries `end_line`, the inclusive last line of the site
//! `path` and `line` name, right after `line`, whatever units are selected (§FS-output-shapes.5.2,
//! §FS-list.3.4.span), and `--size` help says that `lines` counts non-blank lines
//! (§FS-list.1.5). Issue #1503 is the report: a join took `line + full_lines - 1` as the end and
//! fell short on every row, and the real extents came only from `cover --lines` over each file.
//!
//! Every expected end below is read off the fixture's own bytes, never off grund's output. They
//! were written before the fix, as tests rather than goldens because a golden has no skip. The
//! trees are built in the temp directory, so run them with a `TMPDIR` that no git tree or grund
//! config encloses.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

use serde_json::Value;

/// One project with every Markdown, front-matter, value-source and source-declaration row.
const CONFIG: &str = "grund_config_version = 2\nproject_name = \"spans\"\n\n\
                      [schema.kinds.FS]\nfolders = [\"docs/fs\"]\nindex = false\n\n\
                      [schema.kinds.ADR]\nfolders = [\"docs/adr\"]\nindex = false\n\n\
                      [schema.kinds.ADR.fields.front-matter]\npresence = \"must\"\n\n\
                      [schema.kinds.CONST]\nfolders = [\"values\"]\nform = \"value\"\n\
                      index = false\n";

/// The fixture's files, each line numbered in the comment beside it where a test reads it.
const FILES: &[(&str, &str)] = &[
    // 1 decl, 5 `## 1.`, 9 `## 2.`, 13 `### 2.1`, 17 `### 2.2`, 19 text, 20-21 blank at EOF.
    (
        "docs/fs/FS-span.md",
        "# FS-span: Spans\n\nLead text.\n\n## 1. First\n\nFirst body.\n\n## 2. Parent\n\n\
         Parent lead.\n\n### 2.1 Child\n\nChild body.\n\n### 2.2 Last child\n\nLast body.\n\n\n",
    ),
    // 1 heading alone, 2 decl, 6 `## 1.`, 9 blank, 10 a closing heading, 12 prose past every body.
    (
        "docs/fs/FS-bare.md",
        "# FS-bare: Heading only\n# FS-next: Next\n\nNext body.\n\n## 1. Only\n\nOnly body.\n\n\
         # Closing\n\nProse after.\n",
    ),
    // 1 outer, 5 a nested declaration, 9 the outer's section, 11 the last line.
    (
        "docs/fs/FS-nest.md",
        "# FS-outer: Outer\n\nOuter lead.\n\n## FS-inner: Inner\n\nInner body.\n\n\
         ## 1. Outer section\n\nOuter section body.\n",
    ),
    // 1 decl, 5 and 9 two claimants of one section, 11 the last line.
    (
        "docs/fs/FS-dup-a.md",
        "# FS-dup: First home\n\nOne.\n\n## 1. Same\n\nA.\n\n## 1. Same\n\nB.\n",
    ),
    ("docs/fs/FS-dup-b.md", "# FS-dup: Second home\n\nTwo.\n"),
    (
        "docs/fs/FS-gone.md",
        "# FS-gone: [../../src/missing.rs](../../src/missing.rs)\n",
    ),
    (
        "docs/fs/FS-code.md",
        "# FS-code: [../../src/lib.rs](../../src/lib.rs)\n",
    ),
    // 1-7 FS-code's block, 5 its section, 8 code; 10-13 FS-one and 14-16 FS-two share a block,
    // 17 code.
    (
        "src/lib.rs",
        "/// FS-code: Code\n///\n/// Code lead.\n///\n/// ## 1. Detail\n///\n/// Detail body.\n\
         pub fn code() {}\n\n/// FS-one: One\n///\n/// One lead.\n///\n/// FS-two: Two\n///\
         \n/// Two lead.\npub fn two() {}\n",
    ),
    // 1-4 the front matter, 2 and 3 its keys, 5 blank, 6-8 the declaration.
    (
        "docs/adr/ADR-cache.md",
        "---\ndate: 2026-02-03\nstatus: accepted\n---\n\n# ADR-cache: Cache\n\nText.\n",
    ),
    // 2-5 a valid member, 3 and 4 its elements; 6 an invalid member and its invalid element.
    (
        "values/limits.json",
        "{\n  \"CONST-limit\": [\n    40,\n    \"rooms\"\n  ],\n  \"CONST-bad\": [true]\n}\n",
    ),
    // 2-4 a block sequence, 5 a flow sequence on one line.
    (
        "values/more.yaml",
        "# Limits.\nCONST-room:\n  - 12\n  - \"beds\"\nCONST-flow: [1, 2]\n",
    ),
    (
        "README.md",
        "Uses \u{a7}FS-span, \u{a7}FS-bare, \u{a7}FS-next, \u{a7}FS-outer, \u{a7}FS-inner, \
         \u{a7}FS-dup, \u{a7}FS-gone, \u{a7}FS-code, \u{a7}FS-one, \u{a7}FS-two, \
         \u{a7}ADR-cache, \u{a7}CONST-limit, \u{a7}CONST-bad, \u{a7}CONST-room, \
         \u{a7}CONST-flow.\n",
    ),
];

/// A scratch tree, removed on drop; `name` keeps concurrent tests apart.
struct Tree(PathBuf);

impl Tree {
    fn with(name: &str, config: &str, files: &[(&str, &str)]) -> Self {
        let root = std::env::temp_dir().join(format!("grund-1503-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let tree = Self(root);
        tree.write("grund.toml", config);
        for (path, text) in files {
            tree.write(path, text);
        }
        tree
    }

    fn new(name: &str) -> Self {
        Self::with(name, CONFIG, FILES)
    }

    fn write(&self, path: &str, text: &str) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().expect("a parent")).expect("create a directory");
        fs::write(path, text).expect("write a file");
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_grund"))
            .args(args)
            .current_dir(&self.0)
            .env("NO_COLOR", "1")
            .output()
            .expect("run grund")
    }

    /// The stdout of `grund <args>`, which must exit 0.
    fn stdout(&self, args: &[&str]) -> String {
        let output = self.run(args);
        assert_eq!(output.status.code(), Some(0), "grund {args:?}: {output:?}");
        String::from_utf8(output.stdout).expect("UTF-8 stdout")
    }

    /// The NDJSON rows of `grund list <size> --format json [extra…]`.
    fn rows(&self, size: &str, extra: &[&str]) -> Vec<String> {
        let mut args = vec!["list", size, "--format", "json"];
        args.extend_from_slice(extra);
        self.stdout(&args).lines().map(str::to_string).collect()
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// One expected row: `(id, section, path, line, end_line)`.
type Span<'a> = (&'a str, Option<&'a str>, &'a str, u64, u64);

/// The row for `(id, section, path, line)`, exactly one of them.
fn row_at<'r>(rows: &'r [String], (id, section, path, line, _): Span) -> &'r str {
    let found: Vec<&String> = rows
        .iter()
        .filter(|row| {
            let value: Value = serde_json::from_str(row).expect("a JSON row");
            value["id"] == id
                && value["section"].as_str() == section
                && value["path"] == path
                && value["line"] == line
        })
        .collect();
    assert_eq!(
        found.len(),
        1,
        "one row for {id} {section:?} at {path}:{line} in {rows:#?}"
    );
    found[0]
}

/// Each row carries `"line":<line>,"end_line":<end>` with `stub` next: the value and its place.
fn assert_spans(rows: &[String], spans: &[Span]) {
    for span in spans {
        let row = row_at(rows, *span);
        let (_, _, _, line, end) = span;
        let expected = format!(",\"line\":{line},\"end_line\":{end},\"stub\":");
        assert!(row.contains(&expected), "expected `{expected}` in {row}");
    }
}

/// The key that follows `line` in a row.
fn key_after_line(row: &str) -> &str {
    let at = row.find(",\"line\":").expect("a line key") + ",\"line\":".len();
    let rest = row[at..].trim_start_matches(|c: char| c.is_ascii_digit());
    let rest = rest.strip_prefix(",\"").expect("a key after line");
    &rest[..rest.find('"').expect("the key's closing quote")]
}

/// The issue's own shape: a parent section ends where its last subsection ends, blanks at the
/// end of the file included, and that end is not `line + full_lines - 1`.
#[test]
#[ignore = "red until #1503 adds end_line to list --size rows; implement removes this"]
fn a_declaration_and_a_parent_section_end_at_their_last_descendant() {
    let tree = Tree::new("ordinary");
    let rows = tree.rows("--size=lines", &[]);
    let p = "docs/fs/FS-span.md";
    assert_spans(
        &rows,
        &[
            ("FS-span", None, p, 1, 21),
            ("FS-span", Some("1"), p, 5, 8),
            ("FS-span", Some("2"), p, 9, 21),
            ("FS-span", Some("2.1"), p, 13, 16),
            ("FS-span", Some("2.2"), p, 17, 21),
        ],
    );
    for (span, end) in [
        (("FS-span", None, p, 1, 21), 21),
        (("FS-span", Some("2"), p, 9, 21), 21),
    ] {
        let value: Value = serde_json::from_str(row_at(&rows, span)).expect("a JSON row");
        let misread = span.3 + value["full_lines"].as_u64().expect("full_lines") - 1;
        assert_ne!(
            misread, end,
            "line + full_lines - 1 is not the end of {span:?}"
        );
    }
    // Where no body nests and no front matter sits, `cover`'s runs join to the same spans.
    assert_eq!(
        tree.stdout(&["cover", p, "--lines", "1-21"]),
        format!(
            "{p}:1-21\n  1-4  FS-span\n  5-8  FS-span.1\n  9-12  FS-span.2\n  \
             13-16  FS-span.2.1\n  17-21  FS-span.2.2\n"
        )
    );
}

/// A heading the next line's heading ends spans one line; a blank before the heading that ends a
/// body counts, and a closing heading ends it (§FS-declarations.body).
#[test]
#[ignore = "red until #1503 adds end_line to list --size rows; implement removes this"]
fn a_heading_alone_spans_one_line_and_a_blank_before_the_next_heading_counts() {
    let tree = Tree::new("heading");
    let p = "docs/fs/FS-bare.md";
    assert_spans(
        &tree.rows("--size=lines", &[]),
        &[
            ("FS-bare", None, p, 1, 1),
            ("FS-next", None, p, 2, 9),
            ("FS-next", Some("1"), p, 6, 9),
        ],
    );
}

/// A nested declaration is its own site inside the enclosing span, where `cover` hands its lines
/// to the nested owner (§FS-cover.6.2): the span is not the owner run.
#[test]
#[ignore = "red until #1503 adds end_line to list --size rows; implement removes this"]
fn a_nested_declaration_overlaps_the_span_cover_splits() {
    let tree = Tree::new("nested");
    let p = "docs/fs/FS-nest.md";
    assert_spans(
        &tree.rows("--size=lines", &[]),
        &[
            ("FS-outer", None, p, 1, 11),
            ("FS-inner", None, p, 5, 8),
            ("FS-outer", Some("1"), p, 9, 11),
        ],
    );
    assert_eq!(
        tree.stdout(&["cover", p, "--lines", "1-11"]),
        format!("{p}:1-11\n  1-4  FS-outer\n  5-8  FS-inner\n  9-11  FS-outer.1\n")
    );
}

/// Front matter is its own slices, outside the body: `cover` gives its lines to the declaration's
/// front-matter sections, and the declaration's span still starts at its heading.
#[test]
#[ignore = "red until #1503 adds end_line to list --size rows; implement removes this"]
fn front_matter_spans_its_slices_outside_the_declarations_span() {
    let tree = Tree::new("front-matter");
    let p = "docs/adr/ADR-cache.md";
    assert_spans(
        &tree.rows("--size=lines", &[]),
        &[
            ("ADR-cache", None, p, 6, 8),
            ("ADR-cache", Some("front-matter"), p, 1, 4),
            ("ADR-cache", Some("front-matter.date"), p, 2, 2),
            ("ADR-cache", Some("front-matter.status"), p, 3, 3),
        ],
    );
    assert_eq!(
        tree.stdout(&["cover", p, "--lines", "1-8"]),
        format!(
            "{p}:1-8\n  1  ADR-cache.front-matter\n  2  ADR-cache.front-matter.date\n  \
             3  ADR-cache.front-matter.status\n  4  ADR-cache.front-matter\n  5  (no owner)\n  \
             6-8  ADR-cache\n"
        )
    );
}

/// Each claimant of a duplicated declaration or section keeps the span at its own site.
#[test]
#[ignore = "red until #1503 adds end_line to list --size rows; implement removes this"]
fn duplicate_claimants_keep_their_own_spans() {
    let tree = Tree::new("duplicates");
    let (a, b) = ("docs/fs/FS-dup-a.md", "docs/fs/FS-dup-b.md");
    assert_spans(
        &tree.rows("--size=lines", &[]),
        &[
            ("FS-dup", None, a, 1, 11),
            ("FS-dup", None, b, 1, 3),
            ("FS-dup", Some("1"), a, 5, 8),
            ("FS-dup", Some("1"), a, 9, 11),
        ],
    );
}

/// A broken stub's row is its one line, its measurements still null.
#[test]
#[ignore = "red until #1503 adds end_line to list --size rows; implement removes this"]
fn a_broken_stub_spans_its_one_line() {
    let tree = Tree::new("broken-stub");
    let rows = tree.rows("--size=lines", &[]);
    let span = ("FS-gone", None, "docs/fs/FS-gone.md", 1, 1);
    assert_spans(&rows, &[span]);
    assert!(row_at(&rows, span).ends_with("\"lead_lines\":null,\"full_lines\":null}"));
}

/// A source declaration ends at its comment block, or before the next declaration line in it,
/// never in the code below; a paired stub's row carries that span at the target.
#[test]
#[ignore = "red until #1503 adds end_line to list --size rows; implement removes this"]
fn a_source_declaration_ends_at_its_comment_block_and_a_paired_stub_carries_it() {
    let tree = Tree::new("source");
    let p = "src/lib.rs";
    assert_spans(
        &tree.rows("--size=lines", &[]),
        &[
            ("FS-code", None, p, 1, 7),
            ("FS-code", Some("1"), p, 5, 7),
            ("FS-one", None, p, 10, 13),
            ("FS-two", None, p, 14, 16),
        ],
    );
}

/// A paired stub whose target the scan does not read still prints the target's site and span
/// (§FS-declarations.stubs.pairing); the shape of `list-size-stub-unscanned-target-json`.
#[test]
#[ignore = "red until #1503 adds end_line to list --size rows; implement removes this"]
fn a_paired_stub_carries_the_span_of_a_target_outside_the_scan() {
    let config = "grund_config_version = 1\nproject_name = \"fixture\"\n\n[reference]\n\
                  strict = true\nrequire_grounding = false\n\n[id]\nformat = \"{kind}-{slug}\"\n\n\
                  [[kinds]]\nkind = \"FS\"\nfolder = \"docs\"\nindex = false\n\n\
                  [scan]\ninclude = [\"docs\"]\n";
    let files: &[(&str, &str)] = &[
        (
            "source.rs",
            "/// FS-first: First\n///\n/// First lead.\npub fn first() {}\n\
             \n/// FS-second: Second\n///\n/// Second lead.\n///\n/// ## 1. Detail\n///\
             \n/// Second detail.\npub fn second() {}\n",
        ),
        (
            "docs/first.md",
            "# FS-first: [../source.rs](../source.rs)\n",
        ),
        (
            "docs/second.md",
            "# FS-second: [../source.rs](../source.rs)\n",
        ),
        ("docs/uses.md", "Uses \u{a7}FS-first and \u{a7}FS-second.\n"),
    ];
    let tree = Tree::with("outside", config, files);
    let rows = tree.rows("--size=words", &[]);
    assert_eq!(rows.len(), 3, "{rows:#?}");
    assert_spans(
        &rows,
        &[
            ("FS-first", None, "source.rs", 1, 3),
            ("FS-second", None, "source.rs", 6, 12),
            ("FS-second", Some("1"), "source.rs", 10, 12),
        ],
    );
}

/// A value row spans its member or element slice, an invalid one included (§FS-values.2.2.2).
#[test]
#[ignore = "red until #1503 adds end_line to list --size rows; implement removes this"]
fn value_rows_span_their_member_and_element_slices() {
    let tree = Tree::new("values");
    let (json, yaml) = ("values/limits.json", "values/more.yaml");
    assert_spans(
        &tree.rows("--size=lines", &[]),
        &[
            ("CONST-limit", None, json, 2, 5),
            ("CONST-limit", Some("1"), json, 3, 3),
            ("CONST-limit", Some("2"), json, 4, 4),
            ("CONST-bad", None, json, 6, 6),
            ("CONST-bad", Some("1"), json, 6, 6),
            ("CONST-room", None, yaml, 2, 4),
            ("CONST-room", Some("1"), yaml, 3, 3),
            ("CONST-room", Some("2"), yaml, 4, 4),
            ("CONST-flow", None, yaml, 5, 5),
            ("CONST-flow", Some("1"), yaml, 5, 5),
            ("CONST-flow", Some("2"), yaml, 5, 5),
        ],
    );
}

/// An E2E case, which no heading declares, spans line 1 to 1 at its directory, whatever its
/// manifest measures (§FS-declarations.e2e-case.id).
#[test]
#[ignore = "red until #1503 adds end_line to list --size rows; implement removes this"]
fn an_e2e_case_spans_its_first_line() {
    let config = "grund_config_version = 2\nproject_name = \"cases\"\n\n[schema]\n\
                  slug_pattern = \"[a-z][a-z-]*\"\n\n[schema.kinds.E2E]\nfolders = [\"tests/e2e\"]\n";
    let files: &[(&str, &str)] = &[
        ("tests/e2e/login/command.args", "list\n"),
        ("tests/e2e/login/expected.exit", "0\n"),
    ];
    let tree = Tree::with("e2e-case", config, files);
    assert_spans(
        &tree.rows("--size=lines", &[]),
        &[("E2E-login", None, "tests/e2e/login", 1, 1)],
    );
}

/// A glob that selects only a parent section still prints its whole span.
#[test]
#[ignore = "red until #1503 adds end_line to list --size rows; implement removes this"]
fn a_glob_narrowed_section_still_ends_at_its_last_descendant() {
    let tree = Tree::new("glob");
    let rows = tree.rows("--size=lines", &["--glob", "FS-span.2"]);
    assert_eq!(rows.len(), 1, "{rows:#?}");
    assert_spans(
        &rows,
        &[("FS-span", Some("2"), "docs/fs/FS-span.md", 9, 21)],
    );
}

/// `end_line` follows `line` on every row under every unit selection; text rows do not change.
#[test]
#[ignore = "red until #1503 adds end_line to list --size rows; implement removes this"]
fn end_line_follows_line_whatever_units_are_selected() {
    let tree = Tree::new("units");
    for size in [
        "--size",
        "--size=lines",
        "--size=words",
        "--size=bytes,lines",
    ] {
        let rows = tree.rows(size, &[]);
        assert!(!rows.is_empty(), "{size}");
        for row in &rows {
            assert_eq!(key_after_line(row), "end_line", "{size}: {row}");
        }
        assert_spans(
            &rows,
            &[("FS-span", Some("2"), "docs/fs/FS-span.md", 9, 21)],
        );
    }
    let text = tree.stdout(&["list", "--size=lines", "--glob", "FS-span.2"]);
    assert_eq!(text, "FS-span.2  docs/fs/FS-span.md:9  lines=2/6\n");
}

/// The `--size` help line says that `lines` counts non-blank lines (§FS-list.1.5).
#[test]
#[ignore = "red until #1503 adds end_line to list --size rows; implement removes this"]
fn size_help_says_lines_counts_non_blank_lines() {
    let tree = Tree::with("help", CONFIG, &[]);
    let help = tree.stdout(&["list", "--help"]);
    let line = help
        .lines()
        .find(|line| line.trim_start().starts_with("--size"))
        .expect("a --size help line");
    assert!(line.contains("non-blank"), "{line}");
}
