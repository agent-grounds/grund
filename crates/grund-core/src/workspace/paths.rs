//! Which project several `grund fmt` paths discover (§FS-fmt.1.1, §FS-cli.3.2): every path
//! must name something, and every path must discover the context its own one-path run
//! would, before one config is opened for all of them (§AR-resolver.3.5).

use anyhow::{Result, bail};
use std::path::{Path, PathBuf};

use super::scope::{open_holding_refusals, opened, scope_member_root};
use crate::config::{
    Config, Invocation, canonical_config_root, discover_config, discovery_start, nearest_config,
    paths_cli_base, zero_config_root,
};
use crate::model::{format_path, relative_from_base};
use crate::sources::{canonical_path, record_test_config_resolution, refuse_missing_path};

/// The context one path's own run reads (§FS-cli.3.2): the root it is rooted at once a
/// scope inside a member is rewritten onto the member, and whether it reads the
/// workspace wide. `None` is a path no config covers.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct PathContext {
    pub(crate) root: Option<PathBuf>,
    pub(crate) workspace_wide: bool,
}

/// `open()` for one `fmt` run over several `paths` (§AR-resolver.3.5), each opened under
/// `invocation(path)`.
///
/// In this order: every path is asked whether it names anything, in the order given,
/// so a mistyped path is missing rather than a path in another project; then each
/// distinct config the paths climb to is resolved once, every path is classified
/// against the config it climbed to, and the contexts are compared, after discovery
/// and before anything is loaded; then the first path's config is opened from what was
/// already resolved, under the base the paths reduce to (§FS-cli.3.2, §FS-cli.3.4).
pub(crate) fn open_paths(
    paths: &[PathBuf],
    invocation: impl Fn(&Path) -> Invocation,
) -> Result<Config> {
    // §FS-cli.3.2: existence first, path by path in the order given.
    for path in paths {
        refuse_missing_path(path)?;
    }
    let Some(first_path) = paths.first() else {
        bail!("fmt was given no path");
    };
    let starts: Vec<PathBuf> = paths.iter().map(|path| discovery_start(path)).collect();
    let found: Vec<Option<PathBuf>> = (starts.iter())
        .map(|start| nearest_config(start).map(|(dir, _)| dir))
        .collect();
    let root = match &found[0] {
        Some(dir) => canonical_config_root(dir),
        None => zero_config_root(&invocation(first_path), &starts[0]),
    };
    // §FS-cli.3.4: the deepest directory containing every path's one-path base.
    let base = paths_cli_base(paths, &root);
    let first = invocation(first_path).with_cli_base(base.clone());
    open_holding_refusals(first.selection, || {
        // §AR-resolver.3.5: one resolution per distinct config, never one per path.
        let mut resolved: Vec<(Option<PathBuf>, Config)> = Vec::new();
        let mut contexts = Vec::with_capacity(paths.len());
        for (index, path) in paths.iter().enumerate() {
            let key = found[index].as_deref().map(canonical_config_root);
            let at = match resolved.iter().position(|(seen, _)| *seen == key) {
                Some(at) => at,
                None => {
                    record_test_config_resolution();
                    let invocation = invocation(path).with_cli_base(base.clone());
                    resolved.push((key, discover_config(&invocation)?));
                    resolved.len() - 1
                }
            };
            let config = &resolved[at].1;
            contexts.push(path_context(
                config,
                found[index].as_deref(),
                &starts[index],
            ));
        }
        let cwd = std::env::current_dir()
            .and_then(canonical_path)
            .unwrap_or_default();
        refuse_two_contexts(paths, &contexts, &cwd)?;
        let (_, config) = resolved.swap_remove(0);
        opened(config, &first)
    })
}

/// The context a path starting at `start` reads under `config`, the config found in
/// `found` (§FS-cli.3.2).
fn path_context(config: &Config, found: Option<&Path>, start: &Path) -> PathContext {
    let Some(found) = found else {
        return PathContext {
            root: None,
            workspace_wide: false,
        };
    };
    match scope_member_root(config, found, start) {
        Some(member) => PathContext {
            root: Some(canonical_config_root(&member)),
            workspace_wide: false,
        },
        None => PathContext {
            root: Some(config.root.clone()),
            workspace_wide: config.workspace_declared,
        },
    }
}

/// §FS-cli.3.2: the first path beside the first later path whose context differs, each
/// path as written and each root spelled from the working directory.
pub(crate) fn refuse_two_contexts(
    paths: &[PathBuf],
    contexts: &[PathContext],
    cwd: &Path,
) -> Result<()> {
    let Some(later) = (1..contexts.len()).find(|&later| contexts[later] != contexts[0]) else {
        return Ok(());
    };
    bail!(
        "fmt paths must discover one project: {} discovers {} but {} discovers {}; \
         run fmt once per project",
        paths[0].display(),
        spelled_root(cwd, &contexts[0]),
        paths[later].display(),
        spelled_root(cwd, &contexts[later]),
    )
}

/// A context's root as the refusal names it (§FS-cli.3.2): from the working directory,
/// `/`-separated, `..` above it, `.` for the directory itself.
pub(crate) fn spelled_root(cwd: &Path, context: &PathContext) -> String {
    let Some(root) = &context.root else {
        return "no config".to_string();
    };
    let relative = relative_from_base(cwd, root);
    if relative.as_os_str().is_empty() {
        ".".to_string()
    } else {
        format_path(&relative)
    }
}

#[cfg(test)]
#[path = "tests_paths.rs"]
mod tests;
