//! The queries component (§AR-system.2.7): one answer per question, read from
//! the `Catalog` a run already produced — a declaration body (§FS-show), the
//! citers of an ID (§FS-refs), the catalog (§FS-list), per-file coverage
//! (§FS-cover), shell completions (§FS-completions), and the editor's hover and
//! on-type answers (§FS-lsp). A query is the data half: it knows no rendering,
//! because the text and JSON shapes belong to the frontends.
//! `ambiguity.rs` shares show's scanner-recorded home and section refusals with
//! refs (§FS-refs.4), without making a citation query read a declaration body.
//! Both read what a stub points at off the verdict the scan recorded on it, whether
//! or not the walk reached the target (§FS-show.2.3, §AR-scanner.4.6), and decide
//! nothing about the stub themselves (§AR-scanner.4.6).
//!
//! Three files left when §AR-system.2.10 became a component, all one fact: a
//! declaration's body sliced by the spans a scan recorded is a function of the
//! loaded findings rather than of one command's answer, and the checker's
//! lead-budget rule was reading it upward out of this component
//! (§FS-declarations.checks.oversized-lead, §AR-system.4). `body.rs` is `resolver/body.rs` now, the
//! point-body pair `resolver/point_body.rs`, and the E2E case manifest that
//! pair asks for `resolver/e2e_body.rs`, out of `show.rs` with the three text
//! helpers only the slicer reads (§AR-resolver.placement).
//!
//! The module boundary is what §AR-system.4 asks for: an item another component
//! reads is re-exported below, and everything else is the component's own
//! (§AR-core-module-layout.1.1). The submodules are the former `show*`, `list*`
//! and editor-answer category files, one per question — the show entry points,
//! the batch adapter over one loaded context, the catalog's shared citation
//! counts and scope check, the point-size catalog, and the two editor answers.
//! The editor pair is `editor_hover` and `editor_on_type` rather than `lsp` and
//! `on_type`: the engine names no frontend's protocol (§AR-system.4), and what
//! these two hold is the hover body and the keystroke rule of §FS-lsp, which an
//! LSP server transports but does not own (§AR-lsp).
//!
//! Two files came in when §AR-system.2.9 became a module, both because a record
//! the api's contract declared was produced or read here (§AR-system.4).
//! `show_query.rs` is what a show query is asked and what it refuses with — the
//! options of §FS-distribution.3.1 and the typed refusal of §FS-errors.5.2, which
//! `show.rs` raises and the batch read upward. `editor_snapshot.rs` is the
//! editor's snapshot vocabulary of §FS-lsp.1, which the title hover read upward;
//! the walk that *fills* a snapshot stays in `api/lsp_snapshot.rs`, needing the
//! whole pipeline beneath it. What went the other way is the snapshot path
//! canonicalization, down into `model/paths.rs` where the on-type rule and the
//! formatter's suppression both read it (§AR-lsp.5.1).
//!
//! This is the first component whose files were **split** rather than moved.
//! Only data-returning questions stayed here; the five argv/rendering adapters
//! retired with the engine process frontend (§AR-system.2.9.1). The coverage
//! index is `cover` in `api/cover.rs`, while completion scripts are rendered by
//! the CLI. What crosses back the other way is `measure_point_text`, which went
//! down into `config/point_sizes.rs` beside the `PointSizeUnit` whose meaning it
//! is.

mod ambiguity;
mod batch;
mod batch_generation;
mod citation_counts;
mod editor_completion;
mod editor_hover;
mod editor_on_type;
mod editor_snapshot;
mod editor_typing_judge;
mod glob_scope;
mod list_scope;
mod report_scope;
mod selector_refusal;
mod show;
mod show_metadata;
pub(crate) use show_metadata::show_metadata;
mod show_query;
mod size_output;
mod sizes;

pub use batch::{BatchShowFailure, BatchShowQuery, BatchShowRecord, BatchShowRun};
pub use editor_completion::{CitationCompletion, LspCompletionContext};
pub use editor_hover::{
    LspUsage, citation_under_title, cites_clause, link_hover_citations, lsp_hover_with_kind_title,
    lsp_title_hover_body, usage_clause, usage_over_paths,
};
pub use editor_on_type::{DeclaredId, LineEdit, can_replace_trigger_at, on_type_line_edits};
pub use editor_snapshot::{
    LspCitation, LspDeclaration, LspFindingRange, LspShowContext, LspSnapshot, LspSnapshotOpts,
    LspSnapshotWithCompletion, LspSnapshotWithMetadata, LspStub,
};
pub use editor_typing_judge::TypingJudge;
pub use glob_scope::{
    check_coordinate_globs, glob_beside_section, reads_as_coordinate, reads_as_coordinate_glob,
};
pub use show_query::{ShowFormat, ShowMode, ShowOpts, ShowQueryError};
pub use sizes::{
    ListSizeEntry, ListSizeMeasurement, ListSizeOpts, ListSizeOutput, list_sizes,
    list_sizes_with_run_warnings,
};

// What the other components read, each by this module's path (§AR-system.4):
// the whole of what crosses this boundary, and the only thing outside the
// directory that can name any of it.
pub(crate) use ambiguity::declaration_ambiguity_refusal;
pub(crate) use citation_counts::{ListCitationCounts, kind_index_entries_for};
pub(crate) use glob_scope::{GlobSelection, read_globs};
pub(crate) use list_scope::{check_list_scope, unused_leaves_out};
pub(crate) use report_scope::{reported_scope, reports, reports_site};
pub(crate) use selector_refusal::require_unique_literal;
pub(crate) use show::{render_show_output_json, show_declaration_with_home};

// What other components' tests read (§AR-core-module-layout.1.3).
#[cfg(test)]
pub(crate) use show::show_declaration;

// The cases that pin this component, one module per behaviour area
// (§AR-core-module-layout.1.3).
#[cfg(test)]
mod tests_editor_completion;
#[cfg(test)]
mod tests_editor_completion_overlap;
#[cfg(test)]
mod tests_editor_completion_workspace;
#[cfg(test)]
mod tests_editor_multi_line_string;
#[cfg(test)]
mod tests_editor_on_type_zones;
#[cfg(all(test, unix))]
mod tests_editor_two_names;
#[cfg(test)]
mod tests_kind_heads;
#[cfg(test)]
mod tests_lsp_hover;
#[cfg(all(test, unix))]
mod tests_overlay_unstatable_home;
#[cfg(test)]
mod tests_size_spans;
#[cfg(test)]
mod tests_stub_home;
#[cfg(test)]
mod tests_workspace_message_paths;

// §FS-show.2.6, §FS-show.3.3: what the one batch loop in `api` answers through.
pub(crate) use batch::{batch_globs, batch_query_failure, batch_selection, written_coordinate};
pub(crate) use batch_generation::{answered_coordinate, exhaustive_batch_queries};
