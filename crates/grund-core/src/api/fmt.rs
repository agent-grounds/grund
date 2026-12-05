//! The published `fmt` contract (§AR-system.2.9): the normalizer run over one
//! scope, returning the rewritten locations, the paths it could not read and the
//! writes it refused, with no CLI report printed and no exit code mapped
//! (§FS-fmt.3, §AR-bindings.2).

use anyhow::Result;
use std::path::{Path, PathBuf};

use crate::config::display_path;
use crate::model::Finding;
use crate::resolver::{WorkspaceProject, load_fmt_paths_context, load_workspace_context};
use crate::scanner::ApiScanError;
use crate::workspace::scope_is_config_root;

use super::report::{context_run_warnings, public_run_warnings};
pub use crate::writers::{FmtCounts, FmtLockFile};
use crate::writers::{FmtRunOpts, auto_cross_refs_for_scope, fmt_tree, fmt_workspace_projects};

#[derive(Clone)]
#[non_exhaustive]
pub struct FmtOpts {
    /// Where the run starts: the anchor its project is discovered from, and, when
    /// `path_provided` is set, the given `<path>`. A path that names nothing is refused with
    /// `path does not exist: <path>` whatever `path_provided` says.
    pub path: PathBuf,
    /// Whether `path` is the given `<path>` of the CLI command. `false`, the default, makes
    /// `path` only the anchor the project is discovered from, with the whole project in scope,
    /// as for a command given no path.
    pub path_provided: bool,
    /// The given paths of one run over their union (§FS-fmt.1.1). Empty, the default, keeps
    /// `path` and `path_provided` as they are; a non-empty list replaces both, every entry a
    /// given path, and one entry is exactly the run `path` with `path_provided` makes. Every
    /// path must exist and discover one project, or the run is refused before anything is
    /// loaded or written (§FS-cli.3.2).
    pub paths: Vec<PathBuf>,
    pub write: bool,
    pub add_marker: bool,
    pub cross_refs: bool,
}

impl Default for FmtOpts {
    fn default() -> Self {
        Self {
            path: PathBuf::from("."),
            path_provided: false,
            paths: Vec::new(),
            write: false,
            add_marker: false,
            cross_refs: false,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct FmtChange {
    pub path: String,
    pub line: usize,
    /// The rewrite class, and — for a line that expanded a number-only shorthand
    /// — the text it wrote (§FS-fmt.3). A `String` rather than one of four fixed
    /// labels because that detail is per-site. It carries the same text the CLI
    /// row appends — every other kind that fired on the line (§FS-fmt.3.5) and
    /// a lock file's `; creates the file` or `; deletes the file`
    /// (§FS-section-lock.write.report) — so a caller comparing it exactly breaks as
    /// an exact-line script does; read the per-kind counts and the lock-file flag
    /// instead (§FS-distribution.3.2.2).
    pub label: String,
    /// How many rewrites of each kind the change made — the numbers the
    /// `--write` totals sum (§FS-fmt.3.7, §FS-distribution.3.2.2).
    pub counts: FmtCounts,
    /// On a lock row, whether the write creates or deletes the lock file;
    /// `None` elsewhere (§FS-section-lock.write.report).
    pub lock_file: Option<FmtLockFile>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
#[non_exhaustive]
pub struct FmtOutput {
    pub changes: Vec<FmtChange>,
    /// The paths the walk could not read (§FS-fmt.3.1) — the CLI prints these and
    /// exits `2`. Non-empty means the rewrite ran over less than the whole tree.
    pub scan_errors: Vec<ApiScanError>,
    /// The files read but not rewritten, because a link reaches them from outside
    /// the config root (§FS-fmt.2.3.2). The CLI names each one on stderr; the
    /// exit code is untouched, because the refusal is the intended behavior.
    pub refused_writes: Vec<String>,
    /// The run's warning channel (§FS-distribution.3.1): the three `[workspace]`
    /// cautions of §FS-check.3.29, §FS-check.4.10 and
    /// §FS-workspace.6.1.7. A frontend renders each as one CLI-level `warning:`
    /// on stderr (§FS-check.2.1.1).
    ///
    /// Three keep the anchor the engine gave them — the `grund.toml` line their
    /// own message already names — and an editor publishes those on that line
    /// (§FS-lsp.1.1). §FS-check.3.29's is the exception: it carries no
    /// location field at all, states its location inside its own text
    /// (§FS-check.3.29), and reaches an editor off `check`'s report instead,
    /// located and as an error (§FS-check.3.29).
    pub warnings: Vec<Finding>,
}

/// Programmatic `fmt`: run the normalizer and return the changed locations
/// without printing the CLI report or mapping the exit code (§AR-bindings.2).
pub fn format_references(opts: FmtOpts) -> Result<FmtOutput> {
    format_references_with_run_warnings(opts).1
}

/// Additive cautions survive a later refusal (§FS-distribution.3.1).
pub fn format_references_with_run_warnings(opts: FmtOpts) -> (Vec<Finding>, Result<FmtOutput>) {
    let mut cautions = Vec::new();
    let result = format_references_run(opts, &mut cautions);
    (cautions, result)
}

fn format_references_run(opts: FmtOpts, cautions: &mut Vec<Finding>) -> Result<FmtOutput> {
    // §FS-fmt.1.1: a non-empty `paths` replaces `path`/`path_provided`; one path is today's run.
    let (context, scopes, path_provided) = match opts.paths.as_slice() {
        [] => (
            load_workspace_context(&opts.path, opts.path_provided)?,
            vec![opts.path.clone()],
            opts.path_provided,
        ),
        [path] => (
            load_workspace_context(path, true)?,
            vec![path.clone()],
            true,
        ),
        // §AR-resolver.3.5: several paths load once.
        paths => {
            let (context, scopes) = load_fmt_paths_context(paths)?;
            (context, scopes, true)
        }
    };
    let path = scopes[0].as_path();
    let scope_refs: Vec<&Path> = scopes.iter().map(PathBuf::as_path).collect();
    *cautions = context_run_warnings(&context);
    let config = context.render_config().clone();
    let explicit_cross_refs = opts.cross_refs;
    let workspace_for_wrap = if context.workspace_loaded {
        Some(&context)
    } else {
        None
    };
    // §AR-config.1.5: the run's one scope test says whether the path names the root.
    let walk_all_projects = context.workspace_loaded
        && scopes.len() == 1
        && scope_is_config_root(&config.root, path, path_provided);
    let (changes, scan_errors, refused_writes, refused_readings) = if walk_all_projects {
        // §FS-fmt.3.2: complete every project's strict readiness pass before a
        // workspace write can touch the first one. The dry pass also discovers
        // shorthand-triggered strictness and aggregates root/member failures.
        let preflight = fmt_workspace_projects(
            &context,
            &config,
            opts.add_marker,
            explicit_cross_refs,
            false,
        )?;
        let walked = if opts.write {
            fmt_workspace_projects(
                &context,
                &config,
                opts.add_marker,
                explicit_cross_refs,
                true,
            )?
        } else {
            preflight
        };
        (
            walked.changes,
            walked.scan_errors,
            walked.refused_writes,
            walked.refused_readings,
        )
    } else {
        // §FS-fmt.3.2: same guard as above — a bare `--write` and `--write .` name
        // the same scope and must refuse alike, not one quietly resolving
        // cross-refs/shorthands against a set the other just reported incomplete.
        let reusable_findings = (!path_provided)
            .then(|| context.current_project())
            .flatten()
            .and_then(WorkspaceProject::complete_findings);
        let auto_cross_refs = auto_cross_refs_for_scope(&config, &scope_refs, path_provided)?;
        let run_opts = FmtRunOpts {
            add_marker: opts.add_marker,
            cross_refs: explicit_cross_refs || auto_cross_refs,
            write: opts.write,
            render: &config,
            workspace: workspace_for_wrap,
            precomputed_findings: reusable_findings,
            // §FS-fmt.6.1: check previews the same index carve-out write applies.
            index_cross_refs: true,
            settled: None,
        };
        // §FS-fmt.1.1: several paths are one walk, one plan, one write.
        let walked = fmt_tree(&config, &scope_refs, path_provided, &run_opts)?;
        (
            walked.changes,
            walked.scan_errors,
            walked.refused_writes,
            walked.refused_readings,
        )
    };

    Ok(FmtOutput {
        changes: changes
            .into_iter()
            .map(|row| FmtChange {
                path: display_path(&config, &row.path),
                line: row.line,
                label: row.label,
                counts: row.counts,
                lock_file: row.lock_file,
            })
            .collect(),
        scan_errors,
        refused_writes,
        // §FS-fmt.2.3.2: a refused reading is one of the run's warnings, once per file.
        warnings: context_run_warnings(&context)
            .into_iter()
            .chain(public_run_warnings(&config, refused_readings))
            .collect(),
    })
}
