//! The config component (§AR-system.2.3): one validated `Config` per project,
//! read from `grund.toml` and the built-in defaults (§FS-config). It consumes
//! the config file and knows nothing of the tree it describes — no walk, no
//! rule, no frontend.
//!
//! The module boundary is what §AR-system.4 asks for: an item another component
//! reads is re-exported below, and everything else is the component's own
//! (§AR-core-module-layout.1.1). The submodules are the former `config*` category
//! files plus the `Config` record that sat in `model/`: discovery, the record,
//! the reader, and one file per section of `grund.toml` that carries a grammar
//! and cross-key rules of its own — `[[kinds]]` with its built-in defaults,
//! `[citations]`, `[workspace]`, and the grounding pair — which gained the
//! per-kind level lookup `grounding_level_for_kind` when §AR-system.2.6 became a
//! module, the scanner having read it upward out of a checker file. The `[fmt]`
//! section gained a file of the same shape when §AR-system.2.8 became one: the
//! `exclude` glob compiler and the validator this reader refuses a malformed
//! pattern with, which were the formatter's and which `parse.rs` had been
//! reading upward (§AR-system.4). It builds the §FS-fmt.2.5.1 exclusion scope
//! out of them too, since §AR-system.2.11: recognizing what a rewrite may not
//! touch is the grammar's and reads no `Config`, so the compiled matcher is
//! what this component hands down.
//! The TOML basic-string escaper came the same way with the second half of that
//! component: config reads TOML and writes it back out — the `index` literal in
//! `kind.rs`, `grund config show`'s dump, and the `grund.toml` the scaffold
//! generates (§FS-init.2.4) — so the escaper belongs beside them rather than in
//! the writer that held it, which `kind.rs` had been reading upward.
//! `run_warnings.rs` is the run's warning channel, on the `Config` every walking
//! command already holds and in the place the `unread_opted_out_blocks` counter
//! it replaces sat (§DA-engine-renders-nothing, §FS-distribution.3.1).
//! `report_paths.rs` arrived the same way when §AR-system.2.9 became a module:
//! `display_path` is what `[output] relative_paths` *means* (§FS-config.3.6), and
//! every component above this one was reading it out of the deprecated path's
//! `output` category. The spelling it renders through is a function of a `Path`
//! alone and went further down, to `model/paths.rs`; this is the half that needs
//! a `Config`. `command_paths.rs` is its counterpart for a command the user
//! pastes rather than reads: spelled from the working directory instead of the
//! report base, with links resolved, as one shell word (§FS-config-migrate.6.5.1).
//! The concern records of §AR-config.1 are `project.rs` and `rows.rs`, with the
//! invocation's facts in `run.rs` and what is derived once in `compiled.rs`;
//! a kind's declared fields are `fields.rs`, and its slots over them `slots.rs`
//! (§FS-fields.record), and the schema view lowered from them on demand
//! `schema_view.rs` (§AR-config.6.3);
//! `facade.rs` builds `Config` from them and holds every per-run setter
//! (§AR-config.5), and `v1/` is the version-1 reader with its defaults
//! (§AR-config.3).

mod call_scope;
mod citation_places;
mod citations;
mod command_paths;
mod compiled;
mod discovery;
mod exclude_globs;
mod fetch_key;
// §AR-config.9: `grund config explain`'s answer, assembled from the gates.
mod closed_citation_grounding;
pub(crate) mod explain;
mod facade;
#[cfg(test)]
mod facade_sync;
mod fields;
mod file_reading;
mod fmt_block;
mod frame;
mod global_excludes;
mod grounding;
mod guidance;
mod home_remedies;
mod home_requirement;
mod inputs;
mod kind;
mod kinds;
mod member_scope;
pub(crate) mod migrate;
mod mount_edge;
mod paths_base;
mod places;
mod point_sizes;
mod project;
mod project_records;
mod read_name;
mod record;
mod report_paths;
mod rows;
mod run;
mod run_warnings;
mod schema_scaffold_note;
mod schema_slot;
mod schema_value_files;
mod schema_view;
mod scope_roots;
mod slots;
mod sources;
mod v1;
mod v2;
mod validate;
mod vocabulary;
mod walk_bounds;
mod workspace_block;

pub(crate) use crate::sources::{
    check_input_observer, input_read_to_string, observe_input, with_check_input_observer,
};
pub(crate) use citation_places::{CitationPlace, citation_places};
pub use citations::{
    CitationDisjunction, CitationLevel, CitationRules, CitationTarget, KindCitationRules,
    NamespaceMatch,
};
pub(crate) use citations::{parse_citation_target_entry, render_citation_target};
pub(crate) use closed_citation_grounding::{
    ClosedCitationGrounding, GroundingSource, closed_citation_grounding,
};
pub use command_paths::path_word;
pub(crate) use command_paths::{command_directory, command_path};
pub use compiled::Compiled;
pub(crate) use compiled::RefusedHome;
pub(crate) use exclude_globs::ExcludeGlobs;
pub(crate) use fetch_key::{
    fetch_integration_path, fetch_key_name, fetch_key_repair, fetch_key_runs_nothing,
    fetch_key_setting, fetch_names_nothing_reason, fetch_runs_nothing, names_no_executable,
};
pub(crate) use frame::report_path;
pub use frame::{Display, Frame};
pub(crate) use guidance::{format_guidance, kind_format_guidance, source_scope_name};
pub(crate) use project_records::ProjectRecords;
// The parts of the records (§AR-config.1): an embedder reaches them through the
// public fields of `Project`, `Run` and `Compiled`, and this component's tests
// name them here.
#[allow(unused_imports)]
pub use compiled::ScanDemand;
#[allow(unused_imports)]
pub use fields::{FRONT_MATTER, Field, FieldContent, FrontMatterKey, FrontMatterShape, Placement};
pub(crate) use global_excludes::global_excludes_path;
pub(crate) use inputs::{observe_config, observe_config_candidates, observe_ignore_inputs};
pub use kind::{KindConfig, KindIndex, KindResolution};
pub(crate) use mount_edge::{ImportRead, MountEdge};
#[allow(unused_imports)]
pub use places::Owner;
pub(crate) use places::Owners;
pub use point_sizes::{LeadSizeWarning, PointSizeUnit};
pub(crate) use project::file_extension;
#[allow(unused_imports)]
pub use project::{
    CitationSyntax, Citations, FmtPresentation, Grounding, IdGrammar, Import, KindGrounding,
    Members, NoteStyle, OutputPresentation, Presentation, Project, Rules, Rung, Schema, Sources,
    Strength, Threshold,
};
pub use record::{AbsentOptionalNamespace, Config, ConfigLocation, ShorthandPolicy};
pub use rows::{Extent, Form, Kind, Nesting, Place, Row};
pub(crate) use run::{Invocation, Selection, scope_is_config_root};
#[allow(unused_imports)]
pub use run::{Run, RunScope, RunWorkspace};
pub use schema_scaffold_note::ScaffoldNote;
pub use schema_slot::{
    FIELD_DEPTH, SHAPE_DECLARATION, SchemaSlot, ShapeLine, ValueFiles, ValueForm, ValueHome,
};
pub(crate) use schema_view::config_file_read;
pub use schema_view::{
    BadgeRung, EdgeTarget, Junction, NodeClass, SchemaEdge, SchemaNode, SchemaView,
};
#[allow(unused_imports)]
pub use slots::{Content, Handle, Slot};
pub(crate) use walk_bounds::WalkBounds;

// What the other components read, each by this module's path (§AR-system.4):
// the whole of what crosses this boundary, and the only thing outside the
// directory that can name any of it.
pub(crate) use discovery::zero_config_root;
pub(crate) use discovery::{
    config_at, config_file_in, config_file_under, discover_config, discovery_start, home_form_of,
    nearest_config, pending_config, unloaded_string_list, unread_project_name,
};
#[cfg(test)]
pub(crate) use discovery::{load_config, load_config_at};
pub(crate) use file_reading::{FileReading, Readings, written_language};
pub(crate) use fmt_block::fmt_excluded;
pub(crate) use grounding::{
    any_place_grounded, grounding_level_for_kind, grounding_setting, grounding_unit,
    homeless_row_grounding, row_closed_to_every_citation, row_grounding,
    row_grounds_at_any_strength, soft_grounding_rungs,
};
pub(crate) use home_requirement::can_hold_markdown;
pub(crate) use kind::escape_toml_basic;
pub(crate) use kinds::{
    KindEntry, KindField, KindScope, KindTable, KindVerdict, Quote, install_kind_table,
    known_kinds_line, unverifiable_reason,
};
pub(crate) use member_scope::{ancestor_member_entries, member_root_for_scope};
pub(crate) use paths_base::paths_cli_base;
pub(crate) use point_sizes::measure_point_text;
pub(crate) use read_name::NamesVerdict;
pub(crate) use record::{
    DEFAULT_GROUNDING_LEVEL, any_kind_holds_values, guided_kind, kind_front_matter, kind_prefixes,
    kind_uses_values, kind_value_chapter,
};
pub(crate) use report_paths::{display_path, published_finding, run_warning_findings};
pub(crate) use run_warnings::RunWarning;
pub(crate) use scope_roots::{
    canonical_config_root, file_root_rows, root_scope_roots, spelled_under_root,
    unwalked_home_roots, unwalked_homes,
};
pub(crate) use sources::LanguageClass;
pub(crate) use sources::builtin_text_for_suffix;
pub(crate) use v1::{
    DEFAULT_MARKER, DEFAULT_SECTION_SEPARATOR, default_kind_folder, strip_comment,
};
pub(crate) use v2::{holds_glob, joined_value, literal_suffix, selects as selects_v2};
pub(crate) use validate::{citations_table, reject_unaccepted_citation_targets};
pub(crate) use vocabulary::admitted;
pub(crate) use workspace_block::{
    INVALID_ALIAS_PATH_EXPECTED, alias_path_depth, both_member_lists_message,
    has_dot_path_component, invalid_alias_path_segment, invalid_project_alias_message,
    is_valid_project_alias, optional_member_alias_segment,
};

// What only the crate's own test modules read (§AR-core-module-layout.1.3): the
// `[fmt] exclude` validator, which the suppression cases drive directly.
#[cfg(test)]
pub(crate) use fmt_block::validate_fmt_exclude;

// The cases that pin this component, one module per behaviour area
// (§AR-core-module-layout.1.3).
#[cfg(test)]
mod tests_closed_row;
#[cfg(test)]
mod tests_discovery;
#[cfg(test)]
mod tests_empty_kinds;
#[cfg(test)]
mod tests_grounding;
#[cfg(test)]
mod tests_guided_kind;
#[cfg(test)]
mod tests_id_grammar;
#[cfg(test)]
mod tests_kind_heads;
#[cfg(test)]
mod tests_kind_index;
#[cfg(test)]
mod tests_lowering;
#[cfg(test)]
mod tests_lowering_keys;
#[cfg(test)]
mod tests_non_citable_kinds;
#[cfg(test)]
mod tests_readings;
#[cfg(test)]
mod tests_records;
#[cfg(test)]
mod tests_report_paths;
#[cfg(test)]
mod tests_rule_home;
#[cfg(test)]
mod tests_scan_demand;
#[cfg(test)]
mod tests_scan_exclude;
#[cfg(test)]
mod tests_scan_extensions;
#[cfg(test)]
mod tests_schema_slot;
#[cfg(test)]
mod tests_schema_view;
#[cfg(test)]
mod tests_slots;
#[cfg(test)]
mod tests_string_forms;
#[cfg(test)]
mod tests_v2_fields;
#[cfg(test)]
mod tests_v2_lowering;
#[cfg(test)]
mod tests_v2_places;
#[cfg(test)]
mod tests_v2_reader;
#[cfg(test)]
mod tests_v2_refusal_hints;
#[cfg(test)]
mod tests_v2_sources;
#[cfg(test)]
mod tests_validation;

// §FS-distribution.3.3.3: explicit embedding roots never change process cwd.
pub(crate) use call_scope::with_embedding_base;
pub(crate) use call_scope::{
    holding_last_refusals, older_refusal_first, report_path_base, with_config_text,
};
// §FS-cli.3.4: the run's `--path-base`, scoped like the embedding base.
pub use call_scope::{PathBase, with_report_path_base};
