//! The one load of a `grund fmt` run over several paths (§AR-resolver.3.5).

use anyhow::Result;
use std::path::{Path, PathBuf};

use super::context::{WorkspaceContext, load_resolved_workspace_context};
use super::unread_block::settled_run_warnings;
use crate::config::{Invocation, ProjectRecords, Selection};
use crate::model::sort_path_key;
use crate::scanner::walk_scannable_files_reporting;
use crate::sources::record_test_workspace_load;
use crate::workspace::{open_paths, scope_is_config_root, unlisted_workspace_block_run_warnings};

/// The load of one `grund fmt` run over several paths (§AR-resolver.3.5): every path's
/// existence and context settled by [`open_paths`], each distinct config resolved once,
/// then one load entered from the config already resolved, never one per path
/// (§AR-resolver.3.1.1). Answers the scopes the run walks: a path naming the config
/// root alone, since that makes the union the root's whole run, locks included
/// (§FS-fmt.1.1); otherwise every path. A load of one project walked the first path
/// only, so its warnings are taken again over every path's walk: each warning a path's
/// own run prints, once, in one order whatever order the paths came in (§FS-fmt.1.1).
pub(crate) fn load_fmt_paths_context(
    paths: &[PathBuf],
) -> Result<(WorkspaceContext, Vec<PathBuf>)> {
    record_test_workspace_load();
    let invocation = |path: &Path| Invocation::new(path, true, Selection::Project).classify(false);
    let config = open_paths(paths, invocation)?;
    let root = paths
        .iter()
        .find(|path| scope_is_config_root(&config.root, path, true));
    let scopes = match root {
        Some(root) => vec![root.clone()],
        None => paths.to_vec(),
    };
    let mut context =
        load_resolved_workspace_context(ProjectRecords::of(config), &scopes[0], true)?;
    if !context.workspace_loaded && scopes.len() > 1 {
        warn_over_every_path(&mut context, &scopes[1..])?;
    }
    Ok((context, scopes))
}

/// The one-project load's run warnings over the directories every path's walk met, not
/// the first path's alone (§FS-fmt.1.1, §FS-check.3.29): sorted and once each, so
/// `fmt a b` and `fmt b a` warn alike. The other paths are walked, never read.
fn warn_over_every_path(context: &mut WorkspaceContext, rest: &[PathBuf]) -> Result<()> {
    let project = &context.projects[0];
    let config = &project.config;
    let mut dirs = project.findings.walked_dirs.clone();
    for scope in rest {
        let walked =
            walk_scannable_files_reporting(config.schema(), config.frame(), Some(scope), true)?;
        dirs.extend(walked.dirs);
    }
    dirs.sort_by_cached_key(|dir| sort_path_key(dir));
    dirs.dedup();
    let mut warnings = settled_run_warnings(config.run());
    warnings.extend(unlisted_workspace_block_run_warnings(
        config,
        &context.render_config,
        None,
        &dirs,
    ));
    context.run_warnings = warnings;
    Ok(())
}
