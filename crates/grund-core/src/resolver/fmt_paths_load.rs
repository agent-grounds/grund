//! The one load of a `grund fmt` run over several paths (§AR-resolver.3.5).

use anyhow::Result;
use std::path::{Path, PathBuf};

use super::context::{WorkspaceContext, load_resolved_workspace_context};
use crate::config::{Invocation, ProjectRecords, Selection};
use crate::sources::record_test_workspace_load;
use crate::workspace::{open_paths, scope_is_config_root};

/// The load of one `grund fmt` run over several paths (§AR-resolver.3.5): every path's
/// existence and context settled by [`open_paths`], each distinct config resolved once,
/// then one load entered from the config already resolved, never one per path
/// (§AR-resolver.3.1.1). Answers the scopes the run walks: a path naming the config
/// root alone, since that makes the union the root's whole run, locks included
/// (§FS-fmt.1.1); otherwise every path.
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
    let context = load_resolved_workspace_context(ProjectRecords::of(config), &scopes[0], true)?;
    Ok((context, scopes))
}
