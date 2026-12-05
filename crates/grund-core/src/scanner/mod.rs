//! The scanner component (§AR-system.2.5): one walk of the tree that reads every
//! file once and produces `Catalog` — every declaration, section, citation,
//! value binding and grounding unit in it (§FS-check.1, §AR-scanner). It consumes
//! the scope and the grammar, knows no rule and no frontend, and never asks
//! whether it is in a workspace.
//!
//! The module boundary is what §AR-system.4 asks for: an item another component
//! reads is re-exported below, and everything else is the component's own
//! (§AR-core-module-layout.1.1). The submodules are the former `scanner*` and
//! `value_json` category files, one per machine §AR-scanner names — the directory
//! traversal of §AR-scanner.1 in `walk*`, the per-file line pass of
//! §AR-scanner.2 in `file_pass`, the passes it calls out to for citations,
//! values and grounding structure, the tree-level driver that merges one
//! `Catalog` out of many in `tree`, the verdict on each stub that driver reaches
//! once the walk is done (§AR-scanner.4.6) in `stub_homes`, and the
//! off-grammar reconciliation of §FS-config.3.2 in `legacy*`.
//!
//! What the component does **not** hold any more: the `FileStructure` records
//! §AR-scanner.2.7 fills went down into `model/`, because `Catalog` carries them
//! and they are plain data, and five lexical items the flat layout parked here
//! went down into `grammar/` (§AR-system.2.1). The snapshot canonicalization of
//! §AR-lsp.5.1 followed them into `model/paths.rs` when §AR-system.2.9 became a
//! module, the queries and the writers both rebasing a path against it.
//!
//! What the component does not hold any more either, since §AR-system.2.10
//! became one: the qualified half of §FS-config.3.2.6's catalog reconciliation,
//! which takes the whole loaded project set and is `resolver/legacy_promotion.rs`
//! now — leaving it here would have had this component name the record of one
//! above it (§AR-system.4). The per-candidate promotion it calls stays, and
//! three of its steps are `pub(crate)` for that one reader. Three walk-level
//! facts went down into `config/scope_roots.rs` and `model/paths.rs` with the
//! same move — `root_scope_roots`, `canonical_config_root` and `is_hidden`, each
//! a question about a configuration or a `Path` and not about a tree — because
//! workspace was reading all three upward before any scan exists
//! (§AR-resolver.placement).
//!
//! Two more crossings came with §AR-system.2.11. `formatter_wrapper_label_is_citation`
//! went down into `grammar/fmt_cross_refs.rs`, beside the flattening that is its
//! only other caller: whether a `[…](…)` label is a citation the formatter could
//! have wrapped is a question about a token (§DF-show-cross-ref-flattening).
//! And `agent_entrypoints.rs` came the other way, out of the writers: which
//! entrypoint files a repository *has* is a probe over the tree — it resolves
//! symlinks and reads a file for a managed block — and `grund check`'s companion
//! scan was reading it upward out of a component above the checker
//! (§FS-check.3.5, §AR-checker.2.7).
//!
//! What came the other way with that move is `scan_error.rs`: the published form
//! of a scan failure (§FS-check.2.4), which sat in the api's contract while the
//! size catalog and the formatter read it upward (§AR-system.4). It carries the
//! one `pub` name this component now adds to the embedding surface of
//! §AR-core-module-layout.2, so `lib.rs` re-exports `ApiScanError` explicitly
//! beside the component's otherwise `pub(crate)` glob.

mod after_pass;
mod agent_entrypoints;
mod chapter_values;
mod citation_line;
mod citations;
mod conflict_blocks;
mod context;
mod declaration_line;
mod declaration_lines;
mod e2e;
mod e2e_case;
mod e2e_case_failures;
mod e2e_listing;
mod embedded_value_context;
mod embedded_values;
mod extents;
mod file_again_judgement;
mod file_pass;
mod folder_homes;
mod front_matter;
mod global_excludes;
mod json;
mod legacy;
mod legacy_inline;
mod line_owners;
mod markdown_value_bindings;
mod merge;
mod mounted_ignore;
mod off_format;
mod qualified_citations;
mod read_predicate;
mod record;
mod relative_sections;
mod scan_error;
mod scope_probe;
mod section_locks;
mod section_record;
mod slices;
mod stub_homes;
mod toml;
mod tree;
mod units;
mod unmarked_headings;
mod unread_home;
mod value_binding_attempts;
mod value_binding_split;
mod value_context;
mod value_json;
mod value_json_enrollment;
mod value_yaml_subset;
mod values;
mod walk;
mod walk_boundaries;
mod walk_errors;
mod walk_failures;
mod walk_names;
mod walk_order;
mod walk_reporting;
mod walk_roots;
mod walk_union;
mod yaml;
mod yaml_text;

pub use scan_error::ApiScanError;

// What the other components read, each by this module's path (§AR-system.4):
// the whole of what crosses this boundary, and the only thing outside the
// directory that can name any of it.
pub(crate) use agent_entrypoints::{
    AgentEntrypoint, CANONICAL_AGENT_ENTRYPOINT, COMPANION_AGENT_ENTRYPOINTS,
    CanonicalSurfaceReach, CompanionAgentEntrypoint, InitCompanionAgentEntrypoint,
    agents_with_own_entrypoint, companion_agent_entrypoints, companion_workspace_exists,
    existing_init_companion_agent_entrypoints, is_file_or_symlink, is_symlink_to,
    path_missing_without_following_symlinks,
};
pub(crate) use context::{file_home_kind, section_path_is_numeric, title_has_sections};
pub(crate) use declaration_lines::DeclarationLines;
pub(crate) use e2e::e2e_case_dir_name;
pub(crate) use e2e_case_failures::with_e2e_case_failures;
pub(crate) use embedded_value_context::without_value_tag;
pub(crate) use file_again_judgement::file_again_keeps_declarations;
pub(crate) use legacy::{
    collect_local_legacy_markdown_citations, configured_catalog_ids, legacy_catalog_ids,
    match_legacy_tail, promote_legacy_candidate, resolve_id_arg, sort_citations,
};
pub(crate) use markdown_value_bindings::markdown_value_binding_candidates;
pub(crate) use off_format::record_off_format_citations;
pub(crate) use read_predicate::{Unread, extension_refusal, name_refusal};
// Gated as its one reader outside this directory is, `api/tests_embedding_scan_errors.rs`.
#[cfg(all(test, unix))]
pub(crate) use scan_error::scan_error_message;
pub(crate) use scan_error::{
    Absolute, api_scan_error, reported_scan_failure, scan_failure_diagnostic,
    scan_operation_failure,
};
pub(crate) use scope_probe::{
    effective_scope_reads_any_file, effective_scope_reads_planned_file, handed_outward_link,
    outward_link_below, project_configs_below, pruning_pattern, walk_reads_any_file,
};
pub(crate) use section_locks::{may_give_locked_heading, section_locks_present};
pub(crate) use slices::{SliceMiss, SliceSink, record_slices, section_row_title};
pub(crate) use stub_homes::lend_citations;
pub(crate) use tree::{
    ScanError, scan_file_again, scan_tree, scan_tree_strict, scan_tree_with_workspace,
    scan_unwalked_file,
};
pub(crate) use unread_home::fetch_refused_home;
pub(crate) use value_json::folder_value_declarations;
pub(crate) use walk::scan_roots_for;
pub(crate) use walk_reporting::{WalkedTree, walk_scannable_files, walk_scannable_files_reporting};
pub(crate) use walk_roots::unwalked_path_failure;
pub(crate) use walk_union::walk_union;

// The cases that pin this component, one module per behaviour area
// (§AR-core-module-layout.1.3).
#[cfg(test)]
mod tests_chapter_values;
#[cfg(test)]
mod tests_config_scan;
#[cfg(test)]
mod tests_conflict_blocks;
#[cfg(test)]
mod tests_context_homes;
#[cfg(test)]
mod tests_declaration_line_titles;
#[cfg(test)]
mod tests_doc_comment_relative;
#[cfg(all(test, unix))]
mod tests_e2e_case_links;
#[cfg(test)]
mod tests_embedded_value_boundaries;
#[cfg(test)]
mod tests_embedded_values;
#[cfg(test)]
mod tests_escape_position;
#[cfg(test)]
mod tests_excluding_rule;
#[cfg(test)]
pub(crate) mod tests_failure_lines;
#[cfg(test)]
mod tests_file_again_judgement;
#[cfg(test)]
mod tests_file_pass;
#[cfg(test)]
mod tests_front_matter;
#[cfg(test)]
mod tests_inline_site;
#[cfg(test)]
mod tests_kind_heads;
#[cfg(test)]
mod tests_line_owners;
#[cfg(all(test, unix))]
mod tests_link_recovery;
#[cfg(test)]
mod tests_local_section_citations;
#[cfg(test)]
mod tests_off_format;
#[cfg(test)]
mod tests_qualified_citations;
#[cfg(test)]
mod tests_record;
#[cfg(test)]
mod tests_relative_sections;
#[cfg(test)]
mod tests_relative_values;
#[cfg(test)]
mod tests_scan_demand;
#[cfg(all(test, unix))]
mod tests_scan_error;
#[cfg(test)]
mod tests_scope_probe;
#[cfg(test)]
mod tests_section_after_nested_declaration;
#[cfg(test)]
mod tests_section_body_scope;
#[cfg(test)]
mod tests_section_outside_declaration;
#[cfg(test)]
mod tests_source_section_titles;
#[cfg(test)]
mod tests_stub_homes;
#[cfg(test)]
mod tests_toml;
#[cfg(test)]
mod tests_unmarked_headings;
#[cfg(test)]
mod tests_unread_homes;
#[cfg(test)]
mod tests_unwalked_kinds;
#[cfg(all(test, unix))]
mod tests_value_failed_status;
#[cfg(test)]
mod tests_value_json;
#[cfg(test)]
mod tests_value_yaml;
#[cfg(test)]
mod tests_values;
#[cfg(all(test, unix))]
mod tests_walk;
#[cfg(all(test, unix))]
mod tests_walk_errors;
#[cfg(all(test, unix))]
mod tests_walk_failures;
#[cfg(all(test, unix))]
mod tests_walk_names;
#[cfg(all(test, unix))]
mod tests_walk_roots;
#[cfg(test)]
mod tests_word_character_marker;
#[cfg(test)]
mod tests_yaml;
