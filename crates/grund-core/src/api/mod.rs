//! The api component (§AR-system.2.9): the embedding surface — data-returning
//! functions and the public option and output records every frontend is built
//! on (§AR-bindings.2, §FS-distribution.3). It consumes everything below it and
//! writes to no stream, exits no process and knows no frontend.
//!
//! The module boundary is what §AR-system.4 asks for: an item another component
//! reads is re-exported below, and everything else is the component's own
//! (§AR-core-module-layout.1.1). The submodules are one per surface — `check`,
//! `show`, `complete_ids`, `id`, `config`, `cover`, `fmt`, `refs`, `list` and the
//! editor snapshot — beside the private adapters that fill them: the report
//! conversion in `report.rs`, the `refs` walks in `refs_query.rs` and
//! `refs_sites.rs`, the run in
//! `run.rs` with the warnings it folds in, the snapshot's spans in
//! `lsp_ranges.rs` and its report in `lsp_report.rs`. That is the boundary §AR-core-module-layout.2 names and the
//! size register was holding a ceiling for: the contract is what a caller reads,
//! the adapters are the machinery behind it, and no file holds both.
//!
//! Two things came *up* into this component with the split: the check run itself
//! — config, scan, check, cautions, config findings — and the scope cautions of
//! §FS-check.2.2 and §FS-check.4.5 that ride with it. They remain data-returning;
//! the retired `command_check` process adapter was the renderer
//! (§AR-system.2.9.1).
//!
//! Five groups went *down*, each to the lowest component that reads it
//! (§AR-system.4). The published report records `Report`, `Finding` and
//! `FindingSite` are `model/report.rs`'s, beside the internal ones they are
//! rendered from. The show options and the typed show refusal are
//! `queries/show_query.rs`'s and the editor snapshot's records
//! `queries/editor_snapshot.rs`'s, both produced or read by the queries that
//! answer with them. The scan-error record is `scanner/scan_error.rs`'s, the walk
//! being what raises one. And the snapshot path canonicalization of §AR-lsp.5 is
//! `model/paths.rs`'s, because the queries and the writers are siblings and both
//! rebase a path against it. Every one stays `pub` and `lib.rs` re-exports it, so
//! the data-returning embedding surface remains available.

mod check;
mod complete_ids;
mod config;
mod config_adopt;
mod config_findings;
mod config_migrate;
mod config_migrate_extensions;
mod config_migrate_guidance;
mod cover;
mod cover_lines;
mod embedding;
mod embedding_node;
mod embedding_node_show;
mod embedding_outcome;
mod embedding_refs;
pub use embedding_outcome::{ApiFailure, ApiFailureSite, ApiOutcome, ApiPartialOutput};
mod embedding_config;
mod embedding_data;
mod embedding_failure;
mod embedding_integrations;
mod embedding_queries;
mod embedding_snapshot;
mod embedding_snapshot_records;
mod embedding_writers;
mod fmt;
mod guidance;
mod id;
mod list;
mod list_output;
mod lsp_ranges;
mod lsp_report;
mod lsp_snapshot;
mod path_report;
mod refs;
mod refs_annotations;
mod refs_note;
mod refs_query;
mod refs_sites;
mod report;
mod reporting;
mod run;
mod scope_cautions;
mod show;
mod show_batch;
mod unread_configs;
mod unread_roots;

pub use check::{CheckOpts, CheckOutput, check, check_with_opts, check_with_run_warnings, scan};
pub use complete_ids::{CompleteIdsOpts, complete_ids, complete_ids_with_run_warnings};
pub use config::{
    ReferenceStyle, config_explain, config_run_warnings, config_v2_toml, config_warnings,
    effective_config, effective_project, explain_vocabulary, reference_style, schema_view,
    validate_config,
};
#[cfg(test)]
pub(crate) use config_adopt::BETWEEN_CHECKS;
pub use config_adopt::{AdoptOpts, config_adopt};
pub use config_migrate::{MigrateOpts, config_migrate};
pub use cover::{
    CoverCitation, CoverEntry, CoverOpts, CoverOutput, CoverTextCitation, CoverTextEntry,
    CoverTextOutput, cover, cover_text, cover_text_with_run_warnings, cover_with_globs,
    cover_with_run_warnings,
};
pub use cover_lines::{
    CoverLineOwner, CoverLineSection, CoverLines, CoverLinesOpts, CoverLinesOutput, cover_lines,
    cover_lines_with_run_warnings, parse_cover_line_range,
};
pub use embedding::{EmbeddingRequest, embedding_call};
pub use embedding_node::{node_embedding_call, node_request};
pub use fmt::{
    FmtChange, FmtCounts, FmtLockFile, FmtOpts, FmtOutput, format_references,
    format_references_with_run_warnings,
};
pub use id::{IdOpts, IdProposal, IdProposalOutcome, propose_id, propose_id_with_run_warnings};
pub use list::{
    ListEntry, ListOpts, ListOutput, ListSummary, ListValueRoot, list, list_with_run_warnings,
};
pub use lsp_snapshot::{lsp_snapshot, lsp_snapshot_with_completion, lsp_snapshot_with_metadata};
pub use refs::{
    RefHit, RefsOpts, RefsOutcome, RefsOutput, RefsQueryFailure, RefsQueryFailureKind,
    RefsWithMetadata, refs, refs_outcome, refs_with_metadata, refs_with_metadata_and_hint,
    refs_with_text_annotations,
};
pub use refs_sites::{
    RefsSites, RefsSitesHints, RefsSitesOpts, refs_sites_with_run_warnings,
    refs_sites_with_text_annotations,
};
pub use report::render_finding_sites_json;
pub use show::{ShowHints, show, show_from_snapshot, show_with_scope};
pub use show_batch::{show_batch_with_globs, show_batch_with_scope};

// What another component's tests read (§AR-core-module-layout.1.3): the same run
// record and entry point the public `check` API uses.
#[cfg(test)]
pub(crate) use run::run_check;

// What only the crate's own test modules read (§AR-core-module-layout.1.3): the
// run record, which the fixtures drive directly.
#[cfg(test)]
pub(crate) use run::CheckRun;

// The cases that pin this component, one module per behaviour area
// (§AR-core-module-layout.1.3).
#[cfg(test)]
mod tests_check_full_scope;
#[cfg(test)]
mod tests_check_path_scope;
#[cfg(test)]
mod tests_check_run_warnings;
#[cfg(test)]
mod tests_config_migrate_extensions;
#[cfg(test)]
mod tests_config_migrate_from;
#[cfg(test)]
mod tests_config_migrate_gates;
#[cfg(test)]
mod tests_config_migrate_guidance;
#[cfg(test)]
mod tests_config_migrate_opted_out;
#[cfg(test)]
mod tests_config_version_1;
#[cfg(test)]
mod tests_cover_workspace;
#[cfg(test)]
mod tests_e2e_manifest_args;
#[cfg(test)]
mod tests_embedding;
#[cfg(test)]
mod tests_embedding_front_matter;
#[cfg(all(test, unix))]
mod tests_embedding_report_base;
#[cfg(all(test, unix))]
mod tests_embedding_scan_errors;
#[cfg(test)]
mod tests_embedding_site_order;
#[cfg(test)]
mod tests_embedding_sources;
#[cfg(test)]
mod tests_enclosing_unit;
#[cfg(test)]
mod tests_external_facts;
#[cfg(all(test, unix))]
mod tests_fmt_conflicts;
#[cfg(all(test, unix))]
mod tests_fmt_errors;
#[cfg(test)]
mod tests_fmt_paths;
#[cfg(all(test, unix))]
mod tests_fmt_workspace;
#[cfg(test)]
mod tests_init_allocation;
#[cfg(test)]
mod tests_init_guidance;
#[cfg(test)]
mod tests_lsp_block_closer_spans;
#[cfg(all(test, unix))]
mod tests_lsp_failure_names;
#[cfg(test)]
mod tests_multi_line_string;
#[cfg(test)]
mod tests_python_assigned_data;
#[cfg(test)]
mod tests_refs_descendants;
#[cfg(test)]
mod tests_refs_query_failures;
#[cfg(test)]
mod tests_report_order;
#[cfg(test)]
mod tests_rule_overlays;
#[cfg(test)]
mod tests_scan_failure_rendering;
#[cfg(test)]
mod tests_scope_cautions;
#[cfg(test)]
mod tests_shorthand_docstring;
#[cfg(test)]
mod tests_shorthand_surfaces;
#[cfg(all(test, unix))]
mod tests_snapshot_path_text;
#[cfg(test)]
mod tests_string_closes_early;
#[cfg(test)]
mod tests_stub_home_overlays;
#[cfg(test)]
mod tests_stub_overlays;
#[cfg(test)]
mod tests_stub_section_overlays;
#[cfg(test)]
mod tests_unread_home_repairs;
#[cfg(test)]
mod tests_unread_roots;
#[cfg(test)]
mod tests_whole_block;

#[cfg(test)]
mod tests_kind_title_refs;
#[cfg(test)]
mod tests_kind_title_show;
#[cfg(test)]
mod tests_show_anchor;
