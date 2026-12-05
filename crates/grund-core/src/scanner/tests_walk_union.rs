//! The union of several walks (§FS-fmt.1.1): one entry per physical file, in the walk's
//! own order whatever order the walks came in, the first-sorting name kept.

use std::path::{Path, PathBuf};

use super::walk_union;
use crate::scanner::WalkedTree;
use crate::testing::{test_root, write};

fn walk(files: &[PathBuf]) -> WalkedTree {
    WalkedTree {
        files: files.to_vec(),
        ..WalkedTree::default()
    }
}

fn files_of(walks: Vec<WalkedTree>) -> Vec<PathBuf> {
    walk_union(walks).files
}

fn notes(root: &Path) -> (PathBuf, PathBuf, PathBuf) {
    let (a, b, c) = (
        root.join("docs/notes/a.md"),
        root.join("docs/notes/b.md"),
        root.join("docs/other/c.md"),
    );
    for path in [&a, &b, &c] {
        write(path, "text\n");
    }
    (a, b, c)
}

/// §FS-fmt.1.1: overlapping walks give one entry per file, sorted as one walk sorts,
/// and every order of the walks gives the same list.
#[test]
fn overlapping_walks_are_one_sorted_list_in_any_order() {
    let root = test_root("walk-union-overlap");
    let (a, b, c) = notes(&root);
    let expected = vec![a.clone(), b.clone(), c.clone()];
    let walks = [
        vec![a.clone(), b.clone()],
        vec![c.clone()],
        vec![b.clone()],
        vec![a.clone()],
    ];
    let orders: [[usize; 4]; 4] = [[0, 1, 2, 3], [3, 2, 1, 0], [1, 0, 3, 2], [2, 3, 0, 1]];
    for order in orders {
        let given = order.iter().map(|&at| walk(&walks[at])).collect();
        assert_eq!(files_of(given), expected, "{order:?}");
    }
}

/// One walk is the walk as it came, so a run over one path is unchanged.
#[test]
fn one_walk_is_returned_as_it_came() {
    let root = test_root("walk-union-one");
    let (a, b, _) = notes(&root);
    assert_eq!(files_of(vec![walk(&[b.clone(), a.clone()])]), vec![b, a]);
}

/// §FS-fmt.1.1: a file reached under two names is one entry, spelled with the name that
/// sorts first whichever walk named it first; hard links are two files and stay two.
#[cfg(unix)]
#[test]
fn two_names_of_one_file_are_one_entry_and_hard_links_stay_two() {
    let root = test_root("walk-union-names");
    let (a, _, _) = notes(&root);
    std::os::unix::fs::symlink("notes", root.join("docs/alias")).expect("link");
    let aliased = root.join("docs/alias/a.md");
    for given in [
        vec![walk(&[a.clone()]), walk(&[aliased.clone()])],
        vec![walk(&[aliased.clone()]), walk(&[a.clone()])],
    ] {
        assert_eq!(files_of(given), vec![aliased.clone()]);
    }
    let hard = root.join("docs/notes/hard.md");
    std::fs::hard_link(&a, &hard).expect("hard link");
    assert_eq!(
        files_of(vec![walk(&[hard.clone()]), walk(&[a.clone()])]),
        vec![a, hard]
    );
}

/// §FS-fmt.2.3.2: a file outside the root under the name a walk dropped is outside it
/// under the name the union kept.
#[cfg(unix)]
#[test]
fn outside_the_root_under_a_dropped_name_is_outside_under_the_kept_one() {
    let root = test_root("walk-union-outside");
    let (a, _, _) = notes(&root);
    std::os::unix::fs::symlink("notes", root.join("docs/alias")).expect("link");
    let aliased = root.join("docs/alias/a.md");
    let mut outside = walk(&[a.clone()]);
    outside.outside_root.insert(a);
    let union = walk_union(vec![outside, walk(&[aliased.clone()])]);
    assert!(union.outside_root.contains(&aliased));
}
