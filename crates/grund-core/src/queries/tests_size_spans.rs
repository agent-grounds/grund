//! Test module: each size row's `end_line` is the inclusive last line of its site, read off
//! the extents the scan recorded (§FS-list.3.4.span): blank lines before the closing heading
//! and at the end of the file count, a heading alone spans one line, a rejected or plain heading
//! of the declaration's level closes it, each duplicate claimant keeps its own span, and a
//! multi-ID comment block ends each declaration before the next one's line. Every expected end
//! is read off the fixture bytes in the comments beside them.

use super::*;
use crate::testing::{test_root, write};

const CONFIG: &str = "grund_config_version = 2\nproject_name = \"spans\"\n\n\
                      [schema.kinds.FS]\nfolders = [\"docs\"]\nindex = false\n";

/// `(id, section, line, end_line)` for every row of `list_sizes` over `files`.
fn spans(name: &str, files: &[(&str, &str)]) -> Vec<(String, Option<String>, usize, usize)> {
    let root = test_root(name);
    write(&root.join("grund.toml"), CONFIG);
    for (path, text) in files {
        write(&root.join(path), text);
    }
    let output = list_sizes(ListSizeOpts {
        path: root.to_path_buf(),
        ..ListSizeOpts::default()
    })
    .expect("list sizes");
    output
        .entries
        .into_iter()
        .map(|entry| (entry.id, entry.section, entry.line, entry.end_line))
        .collect()
}

fn row(
    id: &str,
    section: Option<&str>,
    line: usize,
    end: usize,
) -> (String, Option<String>, usize, usize) {
    (id.to_string(), section.map(str::to_string), line, end)
}

#[test]
fn blanks_before_the_closing_heading_and_at_the_end_of_the_file_count() {
    // 1 decl, 5 `## 1.`, 6-7 blank, 8 `## 2.`, 10 text, 11-12 blank at EOF.
    let text = "# FS-a: A\n\nLead.\n\n## 1. One\n\n\n## 2. Two\n\nText.\n\n\n";
    assert_eq!(
        spans("size_spans_blanks", &[("docs/FS-a.md", text)]),
        [
            row("FS-a", None, 1, 12),
            row("FS-a", Some("1"), 5, 7),
            row("FS-a", Some("2"), 8, 12),
        ]
    );
}

#[test]
fn a_heading_alone_spans_its_line_and_rejected_and_plain_headings_close_a_body() {
    // 1 a heading alone; 2 decl, 4 `## 1.`, 6 blank, 7 a rejected `# 2.` outside every body.
    let first = "# FS-alone: Alone\n# FS-b: B\n\n## 1. One\n\nOne.\n\n# 2. Stray\n\nAfter.\n";
    // 1 decl, 3 text, 4 blank, 5 a plain heading of the declaration's level, 7 prose.
    let second = "# FS-c: C\n\nBody.\n\n# Notes\n\nAfter.\n";
    assert_eq!(
        spans(
            "size_spans_closing",
            &[("docs/FS-b.md", first), ("docs/FS-c.md", second)]
        ),
        [
            row("FS-alone", None, 1, 1),
            row("FS-b", None, 2, 7),
            row("FS-b", Some("1"), 4, 7),
            row("FS-c", None, 1, 4),
        ]
    );
}

#[test]
fn each_duplicate_claimant_keeps_its_own_span() {
    // 1 decl, 3 and 7 two claimants of `1`, 9 the last line; a second home of 3 lines.
    let a = "# FS-d: D\n\n## 1. Same\n\nA.\n\n## 1. Same\n\nB.\n";
    let b = "# FS-d: Again\n\nTwo.\n";
    assert_eq!(
        spans(
            "size_spans_duplicates",
            &[("docs/FS-d-a.md", a), ("docs/FS-d-b.md", b)]
        ),
        [
            row("FS-d", None, 1, 9),
            row("FS-d", None, 1, 3),
            row("FS-d", Some("1"), 3, 6),
            row("FS-d", Some("1"), 7, 9),
        ]
    );
}

#[test]
fn a_multi_id_comment_block_ends_each_declaration_before_the_next_and_never_in_code() {
    // 1-4 FS-one, 5-7 FS-two (5 a section of it at 7), 8 code.
    let source = "/// FS-one: One\n///\n/// One lead.\n///\n/// FS-two: Two\n///\n\
                  /// ## 1. Detail\npub fn two() {}\n";
    let stubs =
        "# FS-one: [../src/lib.rs](../src/lib.rs)\n\n# FS-two: [../src/lib.rs](../src/lib.rs)\n";
    assert_eq!(
        spans(
            "size_spans_comment_block",
            &[("src/lib.rs", source), ("docs/stubs.md", stubs)]
        ),
        [
            row("FS-one", None, 1, 4),
            row("FS-two", None, 5, 7),
            row("FS-two", Some("1"), 7, 7),
        ]
    );
}
