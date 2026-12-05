//! The resolver component (§AR-system.2.10): the project map workspace expanded
//! out of configs, *loaded* — every project in scope scanned, its off-grammar
//! citations reconciled across the whole set — plus the four answers that are
//! functions of what a run loaded and of nothing else: which project a citation
//! resolves against, a declaration's body by the spans the scan recorded, the
//! link target that body's ID would be wrapped with, and whether a block that
//! opted out leaves a tree no scan reads (§FS-workspace.8, §AR-resolver).
//!
//! It runs scans, which is what puts it **above** the scanner while the config
//! half of the workspace stays below it: member expansion, the claims, scope
//! narrowing and the boundary roots read configs and nothing else, so they are
//! still `workspace/` (§AR-resolver.placement). The test is one question — does
//! the answer need loaded findings, or only configs?
//!
//! The module boundary is what §AR-system.4 asks for: an item another component
//! reads is re-exported below, and everything else is the component's own
//! (§AR-core-module-layout.1.1). Eight groups came from five components, each
//! because a component below was reading it upward or a sibling was answering
//! for it:
//!
//! - `context.rs` and `id_candidates.rs` out of `workspace/`, the loaded project
//!   set and the §FS-workspace.8.1.1 candidate clause that reads it. They are
//!   what had workspace reading the scanner for `ScanError`, the tree scan and
//!   the ID-argument resolver (§AR-system.4).
//! - `legacy_promotion.rs`, the qualified half of §FS-config.3.2.6's catalog
//!   reconciliation, out of `scanner/legacy.rs`: it takes the whole loaded set,
//!   so leaving it there would have had the scanner name this component's
//!   record. The per-candidate promotion it calls stays the scanner's.
//! - `citation_target.rs` out of `checker/support.rs` and
//!   `checker/references.rs`: the one function §AR-resolver.1 is about, and the
//!   pair of borrows it answers with, neither of which is a rule.
//! - `body.rs` with `point_body.rs` and `e2e_body.rs` out of `queries/`, the
//!   slicing of a declaration's body by recorded span, which the checker's
//!   lead-budget rule read upward out of a sibling's answer (§FS-declarations.checks.oversized-lead).
//! - `link_targets.rs` out of `writers/fmt_link_targets.rs`, the link a
//!   declaration's ID resolves to, which the checker's index-entry rule read the
//!   same way (§FS-check.3.18).
//! - `unread_block.rs` out of `workspace/members.rs`, the one half of
//!   §FS-check.4.10 that has to run the walker to answer — and, with it, the
//!   whole of the run's warning channel settled, since this is the lowest
//!   component that can answer all four of its findings (§FS-distribution.3.1).
//! - `shorthand.rs` out of `grammar/shorthand.rs`, the half of the number-only
//!   shorthand that needs the whole run's catalog: whose grammar parses a
//!   qualified token, whose format renders the canonical ID, whose policy lets a
//!   persisted spelling stand (§AR-resolver.4). Recognizing the shape stays
//!   lexical; only resolving it against every loaded project's declarations had
//!   the grammar naming records three components above it (§AR-system.4).
//! - `stub_home.rs` out of `queries/stub_home.rs`, the scanner's pass over a
//!   stub's target the walk did not reach: `show` read a stub's body out of it,
//!   and every reader of a section in `check` and `fmt` asked it as well, so the
//!   query was answering for its siblings (§FS-check.3.2). It went down again,
//!   into the scanner, when the scan came to reach every stub's verdict once and
//!   record the target's declarations on the stub (§AR-scanner.4.6), so no
//!   reader here reads a target any more (§AR-resolver.5).
//!
//! What went the other way, down rather than up, when this component was carved
//! out: three walk-level facts workspace was reading from the scanner at config
//! time — `root_scope_roots` and `canonical_config_root` into
//! `config/scope_roots.rs`, because each reads `[scan] include`, the
//! `[[kinds]]` table and `config.root` and nothing of a tree, and `is_hidden`
//! into `model/paths.rs`, a predicate over a `Path` alone. The test of which
//! declaration is a stub's pointer followed them into `model/` beside
//! `resolve_stub_target`, so the link target could ask it without reading the
//! checker above it; it is the pairing of an ID's declarations by each stub's
//! recorded verdict now (§AR-scanner.4.6).
//! `WorkspaceCitationTarget` and the qualified ID-argument split
//! stayed in `workspace/`: both are answers about configs and entry text, with
//! no scan in them.

mod alias_path;
mod anchor_numbering;
mod body;
mod body_lines;
mod citation_target;
mod context;
mod e2e_body;
mod fmt_paths_load;
mod id_candidates;
mod index_reached;
mod legacy_promotion;
mod link_targets;
mod mount;
mod point_body;
mod project_scan;
mod relative_fingerprint;
mod section_fingerprint;
mod section_lock;
mod settled_headings;
mod shorthand;
mod unread_block;

pub use id_candidates::names_member_id_candidate;

// What the other components read, each by this module's path (§AR-system.4):
// the whole of what crosses this boundary, and the only thing outside the
// directory that can name any of it.
pub(crate) use alias_path::{fetch_place, load_alias_path, load_unscanned};
pub(crate) use body::extract_declaration_body;
pub(crate) use citation_target::{
    WorkspaceCheckTarget, citation_resolves, resolved_coordinate_target, target_for_citation,
};
pub(crate) use context::{
    WorkspaceContext, WorkspaceProject, load_classifying_workspace_context,
    load_narrowable_workspace_context, load_reported_workspace_context,
    load_resolved_workspace_context, load_workspace_context, load_workspace_projects,
};
pub(crate) use e2e_body::show_e2e_case;
pub(crate) use fmt_paths_load::load_fmt_paths_context;
pub(crate) use id_candidates::{
    join_alternatives, member_id_candidates, member_id_refs_hint, with_member_id_candidates,
};
#[cfg(test)]
use link_targets::heading_anchor;
pub(crate) use link_targets::{
    index_link_targets, index_link_targets_for, markdown_link_target,
    markdown_link_target_with_root, numbered_heading_anchor, section_site_anchor,
    takes_heading_anchor,
};
pub(crate) use mount::Mounted;
pub(crate) use point_body::{point_body_pair, point_site_end};
pub(crate) use project_scan::{report_unwalked_path, scan_failure_refusal, stopping_failure};
pub(crate) use section_lock::{
    EntryVerdict, LockJudgement, judge_section_locks, recorded_text_now_at,
};
pub(crate) use settled_headings::SettledHeadings;
pub(crate) use shorthand::{
    ShorthandTargets, expand_shorthand_citations_with_origins, shorthand_token_expansion,
};
pub(crate) use unread_block::settled_run_warnings;

// The cases that pin this component, one module per behaviour area
// (§AR-core-module-layout.1.3).
#[cfg(test)]
mod tests_link_target_body_end;
#[cfg(test)]
mod tests_link_target_fences;
#[cfg(test)]
mod tests_link_target_no_anchor;
#[cfg(test)]
mod tests_mount_equivalence;
#[cfg(test)]
mod tests_section_lock;
#[cfg(test)]
mod tests_section_lock_fingerprint;
#[cfg(test)]
mod tests_shorthand_numeric_run;
#[cfg(test)]
mod tests_shorthand_rewrite;
#[cfg(test)]
mod tests_stub_home;
#[cfg(test)]
mod tests_unread_opted_out_block;
#[cfg(test)]
mod tests_workspace_citations;
