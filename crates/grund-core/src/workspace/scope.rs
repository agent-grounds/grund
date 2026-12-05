//! Which project a path belongs to, and how that project is named in a message
//! (§AR-system.2.4): upward discovery, the member-scope rewrite, the
//! boundary-root population, and the alias every diagnostic spells the result
//! with (§AR-workspace.5.1, §AR-workspace.6, §AR-resolver.3).
//!
//! Split out of the `check` adapter the way `members.rs` was: that file is the
//! `check` command's argument adapter, and resolving a scope to a config is
//! config work every walking command shares, not something `check` owns
//! (§AR-core-module-layout.1).

use crate::sources::{record_test_config_resolution, refuse_missing_path};
use anyhow::Result;
use std::path::Path;

use super::expand::expand_workspace_tree;
use super::findings::reject_absorbed_scan;
use super::members::{WorkspaceMember, expand_workspace_member_list};
use crate::config::display_path;
use crate::config::{
    Config, ConfigLocation, Invocation, RunWarning, Selection, config_at, config_file_in,
    discover_config, discovery_start, holding_last_refusals, invalid_project_alias_message,
    is_valid_project_alias, member_root_for_scope, nearest_config, older_refusal_first,
    reject_unaccepted_citation_targets,
};
use crate::model::format_path;

/// Whether the path names the project's root (§FS-check.1.3.6): the invocation's
/// question, answered in config where the `Run` is built (§AR-config.1.5).
pub(crate) use crate::config::scope_is_config_root;

/// §AR-config.1.5: the one function that builds every `Run`. It discovers the
/// config for the invocation's path, rewrites a scope inside a member onto the
/// member, and populates the boundary the scanner consumes, so each project's
/// `Run` is built once from what the command decided: its selection, its flags,
/// `--path-base` and the editor's buffers (§AR-workspace.5.1, §AR-workspace.6,
/// §AR-resolver.3). Every CLI entry point that walks the tree funnels through
/// here, so workspace handling is identical across `check`, `fmt`, `refs`,
/// `list`, `cover`, `show`, `id`, and completions; the boundary is what stops a
/// root-scope scan from absorbing member declarations into the parent namespace.
/// A `Discovery` selection stops after discovery (§FS-config.1); `Inspection`
/// already selected the member without expanding siblings (§FS-config.4.2).
///
/// It is also where a run learns it holds no workspace, so it is where such a
/// run judges its pinned and `*/` `[citations]` targets, against its own kinds;
/// a run that holds one has them judged where its workspace is expanded
/// (§FS-config.3.9.5, [`crate::config::install_kind_table`]).
///
/// It is also the one place a scanning run refuses a path that names nothing when the caller
/// did not mark the path as given, so a library caller that sets only `path` cannot be
/// answered for the working directory's project (§FS-scan.scope.homes.lookup). It
/// asks once discovery has answered, so a config that refuses to load is still that refusal
/// (§FS-config.1), and before anything is scanned. A marked path is left to the walk, which
/// refuses it with the same function after the boundary below has said its warnings
/// (§FS-scan.scope.homes.lookup). A `Discovery` or `Inspection` run scans nothing and is
/// not asked, nor is [`resolve_workspace_config`], whose path only selects the project.
pub(crate) fn open(invocation: &Invocation) -> Result<Config> {
    open_refusing(
        invocation,
        !matches!(
            invocation.selection,
            Selection::Discovery | Selection::Inspection
        ) && !invocation.path_provided,
    )
}

/// `open()`, refusing a missing path when `refuse_missing` says so: what a command opens with
/// when the invocation it builds marks a path its own caller left unmarked, as `id` reads the
/// whole project from the caller's path (§FS-scan.scope.homes.lookup).
///
/// A config refused for one of the six asked last is refused for an older
/// question first where the run has one: its own pinned targets, or, for a
/// workspace, any refusal its expansion meets (§FS-config-v2.reader.4.order).
pub(crate) fn open_refusing(invocation: &Invocation, refuse_missing: bool) -> Result<Config> {
    open_holding_refusals(invocation.selection, || {
        open_once(invocation, refuse_missing)
    })
}

/// One `open` attempt, asked again for an older refusal where the first met one of the six asked
/// last (§FS-config-v2.reader.4.order): shared by one path's open and several paths' (§AR-resolver.3.5).
pub(super) fn open_holding_refusals(
    selection: Selection,
    mut attempt: impl FnMut() -> Result<Config>,
) -> Result<Config> {
    older_refusal_first(|| {
        let config = attempt()?;
        if holding_last_refusals() && config.workspace_declared && selection != Selection::Discovery
        {
            expand_workspace_tree(&mut config.clone())?;
        }
        Ok(config)
    })
}

fn open_once(invocation: &Invocation, refuse_missing: bool) -> Result<Config> {
    // §AR-resolver.3.1.1: a test can count the resolutions a run makes.
    record_test_config_resolution();
    let config = discover_config(invocation)?;
    if refuse_missing {
        refuse_missing_path(&invocation.path)?;
    }
    opened(config, invocation)
}

/// What `open()` makes of the config discovery resolved for `invocation`: the member-scope
/// rewrite, the pinned targets and the workspace boundary (§AR-config.1.5).
pub(super) fn opened(mut config: Config, invocation: &Invocation) -> Result<Config> {
    let inspection = matches!(
        invocation.selection,
        Selection::Discovery | Selection::Inspection
    );
    if !inspection {
        config = config_for_member_scope(config, invocation)?;
    }
    if !config.workspace_declared {
        reject_unaccepted_citation_targets(&config, &config.kind_table())?;
    }
    if inspection {
        return Ok(config);
    }
    apply_workspace_boundary(&mut config)?;
    Ok(config)
}

/// `open()` at a known config root, with no upward walk: what `init` reads of a
/// directory it already found a config in (§FS-init.2.3.4), under a run that
/// has decided nothing else.
pub(crate) fn open_at(root: &Path, cli_base: &Path) -> Result<Config> {
    config_at(
        root,
        cli_base,
        None,
        &Invocation::new(root, false, Selection::Project),
    )
}

/// `open()` for a command whose path only selects the project, with no flag
/// of its own (§FS-workspace.8.8). It scans nothing from the path, which may name an editor's
/// unsaved buffer, so it does not refuse one that is missing; a walk that starts there still
/// does (§FS-scan.scope.homes.lookup).
pub(crate) fn resolve_workspace_config(path: &Path) -> Result<Config> {
    open_refusing(&Invocation::new(path, true, Selection::Project), false)
}

/// §AR-workspace.6: a workspace-declared scan must never descend into member
/// roots. The boundary is the same list that `run_workspace_check`
/// computes; setting it on the Config makes the scanner skip those subtrees.
///
/// §FS-check.3.29, §FS-check.3.30, §FS-check.4.10: it is also where the block a
/// run is rooted at is asked what that boundary leaves it — anything to read, and
/// anything it reads that nobody else will. Every command that walks resolves its
/// config through here, so asking at this one point is what puts the absorbed scan's
/// refusal and the unread block's warning on `list`, `refs`, `cover` and `fmt` rather
/// than on `check` alone. Asking *here*, before the expansion below, is what keeps
/// the warning to once per block per run, since a workspace-wide run expands the same
/// block a second time, and what makes the refusal win over a later expansion's. A
/// run narrowed inside a member never populates the parent block's boundary
/// (`config_for_member_scope` rewrites first), so it stays silent about a block it
/// is not reading through.
///
/// §FS-check.4.10 is posed with no project roots *here*, unlike the blocks below,
/// which are held until the expansion knows where the run's projects are. It can
/// be, and the reason is what makes this block different: it is the run's root and
/// it is no project, so every project the run goes on to load lies inside one of
/// the members expanded above — the block's own member boundary is already the
/// whole prune, and a list of project roots would add nothing to it
/// (§FS-workspace.6). It lands on the run's own config, which is the one every
/// walking command still holds when it decides what to render (§FS-check.2.1,
/// §FS-distribution.3.1).
pub(crate) fn apply_workspace_boundary(config: &mut Config) -> Result<()> {
    let Some(members) = populate_workspace_boundary(config)? else {
        return Ok(());
    };
    // §FS-check.4.9: the absent optional entries are dropped here on purpose. This
    // is the boundary pass; the announcement needs the alias path each namespace is
    // spelled with, which only the expansion walk composes (`expand_workspace_tree`).
    reject_absorbed_scan(config, &members)?;
    let unread = RunWarning::unread_block(config, Vec::new());
    config.extend_run_warnings(unread);
    Ok(())
}

/// Populate the exact §AR-workspace.6 boundary the scanner consumes, without
/// choosing whether the caller should emit the check-time workspace diagnostics.
pub(crate) fn populate_workspace_boundary(
    config: &mut Config,
) -> Result<Option<Vec<WorkspaceMember>>> {
    if !config.workspace_declared {
        return Ok(None);
    }
    let members = expand_workspace_member_list(config)?.members;
    config.set_workspace_boundary_roots(members.iter().map(|member| member.root.clone()).collect());
    Ok(Some(members))
}

/// §FS-scan.projects.member: when the requested scope lies inside a
/// configured workspace member, rewrite the resolved config so the run is
/// rooted at the member rather than the workspace root. This applies whether
/// the member has its own `grund.toml` or not — either way a
/// member-scoped command runs as an independent project, with member defaults
/// when no member config exists (§FS-workspace.2, §FS-workspace.5.1).
fn config_for_member_scope(mut config: Config, invocation: &Invocation) -> Result<Config> {
    if !config.workspace_declared {
        return Ok(config);
    }
    let start = discovery_start(&invocation.path);
    let discovered_dir = nearest_config(&start)
        .map(|(dir, _)| dir)
        .unwrap_or_else(|| config.root.clone());
    if let Some(member_root) = scope_member_root(&config, &discovered_dir, &start) {
        config = config_at(&member_root, &config.cli_base, None, invocation)?;
    }
    Ok(config)
}

/// The member a scope starting at `start`, under the config found in `discovered_dir`, is
/// rewritten onto (§FS-scan.projects.member): asked once per path of one run, of the config
/// resolved once for all of them (§AR-resolver.3.5).
pub(super) fn scope_member_root(
    config: &Config,
    discovered_dir: &Path,
    start: &Path,
) -> Option<std::path::PathBuf> {
    if !config.workspace_declared {
        return None;
    }
    let entries: Vec<_> = config
        .workspace_members
        .iter()
        .chain(config.workspace_optional_members.iter())
        .cloned()
        .collect();
    member_root_for_scope(&config.root, discovered_dir, &start, &entries)
}

pub(super) fn workspace_members_error(config: &Config, message: String) -> anyhow::Error {
    config_location_error(config, config.workspace_members_source.as_ref(), message)
}

pub(super) fn project_name_error(config: &Config, message: String) -> anyhow::Error {
    config_location_error(config, config.project_name_source.as_ref(), message)
}

/// The config load error about a key of `config`'s own file, located at `source`.
/// It names that file on disk too, as the error a load raises does, so an editor
/// marks a `[workspace]` or `project_name` refusal where it marks a parse error
/// (§FS-lsp.2.2.4).
pub(crate) fn config_location_error(
    config: &Config,
    source: Option<&ConfigLocation>,
    message: String,
) -> anyhow::Error {
    // §FS-distribution.3.3.2: the config key owns the location and classification.
    let mut failure = crate::model::OperationDiagnostic::new(
        "config",
        "config",
        config_location_message(source, message),
    );
    failure.path = source.map(|s| format_path(&s.path));
    failure.line = source.map(|s| s.line);
    failure.file = source.and_then(|_| config_file_in(&config.root));
    failure.into()
}

/// The breadcrumb every diagnostic about a config key wears — `<config>:<line>:`
/// ahead of the sentence (§FS-config.4.3) — built apart from the error above
/// because a *warning* about such a key needs the same one and is not an error
/// (§FS-check.3.29).
pub(crate) fn config_location_message(source: Option<&ConfigLocation>, message: String) -> String {
    match source {
        Some(source) => format!("{}:{}: {message}", format_path(&source.path), source.line),
        None => message,
    }
}

pub(super) enum RootMode {
    Root,
    Member,
}

/// Phrase a workspace project's identity for a launch-time error message: the
/// root collapses to `workspace root`, members render as `workspace member
/// `<rel-path>``. §GOAL-friendliness-first.1 — duplicate-alias and
/// invalid-alias errors are CLI-level (no `path:line:`), so they have to name
/// the source project in the message itself.
pub(super) fn project_label(root_config: &Config, project_root: &Path) -> String {
    if project_root == root_config.root {
        "workspace root".to_string()
    } else {
        format!(
            "workspace member `{}`",
            display_path(root_config, project_root)
        )
    }
}

/// Render the two colliding project roots for `duplicate workspace project
/// alias`. When both are members we fold the shared `workspace member` prefix
/// (`workspace members `a` and `b``); when one side is the root we keep the
/// asymmetric pairing (`workspace root and workspace member `b``).
pub(super) fn duplicate_alias_sites(root_config: &Config, first: &Path, second: &Path) -> String {
    let first_is_root = first == root_config.root;
    let second_is_root = second == root_config.root;
    if !first_is_root && !second_is_root {
        return format!(
            "workspace members `{}` and `{}`",
            display_path(root_config, first),
            display_path(root_config, second)
        );
    }
    format!(
        "{} and {}",
        project_label(root_config, first),
        project_label(root_config, second)
    )
}

/// §AR-workspace.5.3: the single canonical place that derives a project's
/// workspace alias. `project_name` wins; otherwise the member directory's
/// basename, or the literal `root` for an unnamed workspace root. Whichever
/// source fires, the result is validated against the alias slug grammar so a
/// bad name fails fast at workspace expansion, not later inside a citation.
pub(super) fn derive_alias(
    config: &Config,
    member_root: Option<&Path>,
    mode: RootMode,
) -> std::result::Result<String, String> {
    let alias = match (&config.project_name, &mode) {
        (Some(name), _) => name.clone(),
        (None, RootMode::Root) => "root".to_string(),
        (None, RootMode::Member) => {
            // Members always have a canonical absolute path with a final
            // component; the basename fallback is the alias source defined in
            // §AR-workspace.5.3.
            let path = member_root.expect("member alias derivation needs a member root");
            path.file_name()
                .and_then(|name| name.to_str())
                .expect("workspace member root has a final UTF-8 path component")
                .to_string()
        }
    };
    if is_valid_project_alias(&alias) {
        Ok(alias)
    } else {
        Err(invalid_project_alias_message(&alias))
    }
}
