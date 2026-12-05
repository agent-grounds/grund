//! The union of several walks of one project (§FS-fmt.1.1, §AR-resolver.3.5): what
//! `grund fmt` over several paths walks, as one walk would have listed it.

use std::collections::BTreeSet;
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::path::PathBuf;

use super::walk_failures::{one_report_per_entry, sort_failures};
use super::walk_order::sort_paths;
use super::walk_reporting::WalkedTree;
use crate::model::sort_path_key;
use crate::sources::physical_path_key;

/// One walk listing every file the given walks list, once each (§FS-fmt.1.1).
///
/// One walk is returned as it stands, so a run over one path is the run it always
/// was. Several are merged: files compared by the physical path, so overlapping
/// folders and two spellings of one file are one entry, and hard links, two
/// files, stay two; sorted with the walk's own order, so the order the paths were
/// given in changes nothing; and a file reached under two names keeps the one
/// that sorts first, the name one walk of both would have kept. A file any walk
/// refused for a reading conflict stays refused in the union, so a narrower path
/// that met only one of its names cannot bring it back.
pub(crate) fn walk_union(mut walks: Vec<WalkedTree>) -> WalkedTree {
    if walks.len() == 1
        && let Some(walk) = walks.pop()
    {
        return walk;
    }
    let mut union = WalkedTree::default();
    let mut files = Vec::new();
    for walk in walks {
        files.extend(walk.files);
        union.errors.extend(walk.errors);
        union.outside_root.extend(walk.outside_root);
        union.dirs.extend(walk.dirs);
        union.root_scope |= walk.root_scope;
        union.unread_roots.extend(walk.unread_roots);
        union.folder_names.extend(walk.folder_names);
        union.reading_conflicts.extend(walk.reading_conflicts);
        union.reading_moves.extend(walk.reading_moves);
        union.e2e_cases.extend(walk.e2e_cases);
    }
    let refused: BTreeSet<PathBuf> = union
        .reading_conflicts
        .iter()
        .flat_map(|conflict| conflict.names.iter().map(|name| physical_path_key(name)))
        .collect();
    sort_paths(&mut files);
    let mut kept: HashMap<PathBuf, PathBuf> = HashMap::new();
    for path in files {
        let key = physical_path_key(&path);
        if refused.contains(&key) {
            continue;
        }
        match kept.entry(key) {
            Entry::Vacant(entry) => {
                entry.insert(path.clone());
                union.files.push(path);
            }
            // §FS-fmt.2.3.2: outside the root by any name is outside it by the kept one.
            Entry::Occupied(entry) => {
                if union.outside_root.contains(&path) {
                    union.outside_root.insert(entry.get().clone());
                }
            }
        }
    }
    sort_failures(&mut union.errors);
    union.errors.dedup();
    union.failure_names = one_report_per_entry(&mut union.errors);
    sort_paths(&mut union.dirs);
    union.dirs.dedup();
    sort_paths(&mut union.folder_names);
    union.folder_names.dedup();
    sort_paths(&mut union.e2e_cases);
    union.e2e_cases.dedup();
    // §FS-fmt.1.1: the lists that reach a warning sort by the name they report, so the
    // warnings come in one order whatever order the paths were given in.
    union
        .unread_roots
        .sort_by_cached_key(|row| (sort_path_key(&row.config), row.line, row.written.clone()));
    dedup_unordered(&mut union.unread_roots);
    union.reading_conflicts.sort_by_cached_key(|conflict| {
        conflict
            .names
            .iter()
            .map(|name| sort_path_key(name))
            .collect::<Vec<_>>()
    });
    dedup_unordered(&mut union.reading_conflicts);
    union
        .reading_moves
        .sort_by_cached_key(|moved| sort_path_key(&moved.file));
    dedup_unordered(&mut union.reading_moves);
    union
}

/// Drops every repeat of an entry, keeping the first.
fn dedup_unordered<T: PartialEq>(items: &mut Vec<T>) {
    let mut seen: Vec<T> = Vec::with_capacity(items.len());
    for item in items.drain(..) {
        if !seen.contains(&item) {
            seen.push(item);
        }
    }
    *items = seen;
}

#[cfg(test)]
#[path = "tests_walk_union.rs"]
mod tests;
