//! §AR-config.1.5: what one invocation decided and what workspace expansion
//! learned about this checkout. No `Run` field is read from a file, so nothing
//! here is a key and nothing here is lowered; a command-line override of a
//! file's value is a `Run` fact the façade applies over the `Project`'s.
//!
//! What a command decides arrives as an `Invocation`, handed to `open()` in the
//! workspace component, which builds every `Run` from it once
//! (§AR-config.1.5); nothing assigns a scope field of a built `Run`, and the
//! block render's copy without the run's flag is [`Run::as_written`].

use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::call_scope::{PathBase, report_path_base};
use super::kinds::KindTable;
use super::mount_edge::{ImportRead, MountEdge};
use super::record::{AbsentOptionalNamespace, Config};
use super::run_warnings::RunWarning;
use crate::model::Diagnostic;
use crate::sources::{Buffers, Spellings};

/// §AR-config.1.5: one invocation's facts about one project.
#[derive(Clone)]
pub struct Run {
    /// The config root (§FS-config.1).
    pub root: PathBuf,
    /// The base reports use when `[output] relative_paths = false`
    /// (§FS-config.3.6.1).
    pub cli_base: PathBuf,
    /// The config file this run read, as a report path (§FS-config.1).
    pub config_file: Option<PathBuf>,
    /// The file the read one outranks (§FS-config.1.1).
    pub redundant_config_file: Option<PathBuf>,
    /// Whether discovery found no config at or above where it started, so the
    /// run is held to the built-in defaults (§FS-check.2.2.2). Not the same as
    /// `config_file` being `None`: a workspace member with no file of its own
    /// is loaded under its workspace's config, which this run did read.
    pub(crate) found_no_config: bool,
    /// The directory the load spelled every relative location it recorded from:
    /// `config_file`, `redundant_config_file` and a `grund.toml` row's
    /// (§FS-errors.4), kept so a reader joins one back where it was spelled.
    pub(crate) location_base: PathBuf,
    pub scope: RunScope,
    pub workspace: RunWorkspace,
    /// The run's warning channel (§FS-distribution.3.1).
    pub(crate) warnings: Vec<RunWarning>,
    /// The run's `--path-base`, when the caller passed one: it outranks
    /// `relative_paths` for every project the run loads (§FS-cli.3.4). Taken
    /// from the call scope when the run is made, so members carry it too.
    pub(crate) path_base: Option<PathBase>,
    /// The editor's open documents, keyed by physical path, which every reader
    /// of this run reads as the files they name (§AR-system.2.13).
    pub(crate) buffers: Buffers,
    /// Every in-tree name that reached a file, which the walk publishes here and the reading rule
    /// reads (§AR-scanner.1.8, §AR-config.1.6).
    pub(crate) spellings: Spellings,
}

/// §AR-config.1.5: the scope this invocation asked for.
#[derive(Clone)]
pub struct RunScope {
    /// `grund check --full` (§FS-check.1.3).
    pub full: bool,
    /// An explicit path below the config root (§FS-check.1.3.6).
    pub resolution_wide: bool,
    /// Whether the scan classifies citing sides (§AR-scanner.2.4).
    pub classify_citation_sources: bool,
    /// The `cover --lines` ranges (§FS-cover.6.1).
    pub owner_lines: Vec<(usize, usize)>,
    /// `grund check --require-grounding`, which turns the `[reference]` default
    /// on for this run and never off (§FS-check.3.6).
    pub require_grounding: bool,
}

/// §AR-config.1.5: what expansion learned about the workspace around this
/// project (§AR-workspace.6, §FS-workspace.6.1.5, §FS-check.4.9).
#[derive(Clone, Default)]
pub struct RunWorkspace {
    pub boundary_roots: Vec<PathBuf>,
    pub project_roots: Vec<PathBuf>,
    pub scope_path: String,
    pub absent_optional: Vec<AbsentOptionalNamespace>,
    /// Whether any `[workspace]` block expansion walked lists an optional member,
    /// present or absent, which arms the absence check (§FS-check.1.4.1).
    pub(crate) lists_optional: bool,
    /// The run's kind table, built once where the workspace is expanded
    /// (§AR-config.1.5); `None` in a run that expanded none, whose
    /// table is its one project's.
    pub(crate) kinds: Option<Arc<KindTable>>,
    /// The canonical root of the mounted root this project was loaded under, or
    /// `None` for a project the run reached by its own tree
    /// (§FS-remote-projects.mount.rule). It is the one switch both halves of the
    /// mount read: the walk takes its ignore files at and below it and none above
    /// (§FS-remote-projects.ignore, §AR-scanner.1.1), and the climb for a claim
    /// above the project stops there (§FS-imports.declaration.root).
    pub(crate) mounted_root: Option<PathBuf>,
    /// This project's alias path below the last import edge that reached it, empty
    /// for that edge's own project; `None` outside a mount (§FS-imports.writes.answer).
    pub(crate) import_below: Option<String>,
    /// The canonical root of every mount the run loaded, each of whose files is
    /// reported where it is, relative to the report base (§FS-imports.paths).
    pub(crate) mounted_roots: Vec<PathBuf>,
    /// The mounts this run's blocks declare, each the edge to one mounted root;
    /// the loader reads them off the run's own config (§AR-resolver.mount).
    pub(crate) mounts: Vec<MountEdge>,
    /// Every import edge the run reached, the whole tree's, stamped on each
    /// project's run once the mounts are loaded (§FS-imports.checks).
    pub(crate) imports_read: Vec<ImportRead>,
    /// The config findings of the set §FS-check.4.11 names — the root's config,
    /// each project expansion returned and each `include_root = false` block it
    /// reached — in check's report order, which `grund config validate` stores
    /// once it has expanded the tree (§FS-config.4.1, §FS-check.4.11); `None`
    /// in a run that stored none, whose findings are its one config's.
    pub(crate) config_findings: Option<Vec<Diagnostic>>,
    /// The config of each `include_root = false` block expansion reached below
    /// the run's root, in the order it reached them (§AR-config.1.5). Not a
    /// project, so expansion returns none of them; it loads each to read its
    /// members, and keeps it here for the two questions asked of a block itself:
    /// its config findings (§FS-check.4.11) and whether its tree holds files
    /// nothing reads (§FS-check.4.10).
    pub(crate) opted_out_blocks: Vec<Config>,
}

impl Default for RunScope {
    /// No path, no flag: the configured scope, the citing side classified,
    /// which every read-only command turns off (§AR-scanner.2.4, §AR-benchmarks).
    fn default() -> Self {
        Self {
            full: false,
            resolution_wide: false,
            classify_citation_sources: true,
            owner_lines: Vec::new(),
            require_grounding: false,
        }
    }
}

/// §AR-config.1.5: which projects a command loads and what its path bounds for
/// resolution (§FS-scan.path, §FS-scan.projects). Each command keeps its own.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Selection {
    /// The config discovery finds for the path, with no member rewrite and no
    /// boundary: what init reads and the embedding preflight climbs.
    Discovery,
    /// Member-aware config inspection without workspace expansion
    /// (§FS-config.4.2, §FS-schema.2).
    Inspection,
    /// The project the path belongs to, resolved within its tree:
    /// `cover`, `fmt` and the editor's lookups.
    Project,
    /// `check`, `show`, `list`, `refs` and `id`: below the root the path bounds the
    /// report, never resolution (§FS-scan.path, §FS-scan.path.refs, §FS-check.1.3.6).
    Check,
    /// The editor snapshot: `Check`'s two scopes in a project with no
    /// `[workspace]` (§AR-lsp.5.1.1), and an explicit zero-config folder is the
    /// project's root (§FS-lsp.2.2.1).
    Editor,
}

/// §AR-config.1.5: what one invocation decided, the one argument every `Run` is
/// built from: the path and what the command selects with it, its flags,
/// `--path-base` and the editor's buffers.
#[derive(Clone)]
pub(crate) struct Invocation {
    pub(crate) path: PathBuf,
    pub(crate) path_provided: bool,
    pub(crate) selection: Selection,
    /// Every scope fact but `resolution_wide`, which `selection` derives once
    /// the root is known.
    pub(crate) scope: RunScope,
    pub(crate) path_base: Option<PathBase>,
    pub(crate) buffers: Buffers,
    /// The CLI base several paths reduce to (§FS-cli.3.4); `None` derives it from `path`.
    pub(crate) cli_base: Option<PathBuf>,
}

impl Invocation {
    /// A command's invocation over `path`, carrying the `--path-base` its caller
    /// scoped (§FS-cli.3.4): read here, once, where the binding's call becomes
    /// an argument, and nowhere a `Run` is built.
    pub(crate) fn new(path: &Path, path_provided: bool, selection: Selection) -> Self {
        Self {
            path: path.to_path_buf(),
            path_provided,
            selection,
            scope: RunScope::default(),
            path_base: report_path_base(),
            buffers: Buffers::default(),
            cli_base: None,
        }
    }

    /// The report base of a run over several paths, reduced from each path's own
    /// (§FS-cli.3.4), in place of the one `path` alone gives.
    pub(crate) fn with_cli_base(mut self, cli_base: PathBuf) -> Self {
        self.cli_base = Some(cli_base);
        self
    }

    /// `grund check --full` (§FS-check.1.3).
    pub(crate) fn full(mut self, full: bool) -> Self {
        self.scope.full = full;
        self
    }

    /// Whether the scan classifies citing sides (§AR-scanner.2.4).
    pub(crate) fn classify(mut self, classify: bool) -> Self {
        self.scope.classify_citation_sources = classify;
        self
    }

    /// The `cover --lines` ranges (§FS-cover.6.1).
    pub(crate) fn owner_lines(mut self, lines: Vec<(usize, usize)>) -> Self {
        self.scope.owner_lines = lines;
        self
    }

    /// `--require-grounding`: on for this run, never off (§FS-check.3.6).
    pub(crate) fn require_grounding(mut self, require: bool) -> Self {
        self.scope.require_grounding = require;
        self
    }

    /// The editor's open documents (§AR-config.1.5).
    pub(crate) fn buffers(mut self, buffers: Buffers) -> Self {
        self.buffers = buffers;
        self
    }

    /// Whether the path is the project's root, however it was spelled: the
    /// question `--full` and a workspace-wide run both ask (§FS-check.1.3.6,
    /// §FS-workspace.5).
    pub(crate) fn names_root(&self, root: &Path) -> bool {
        scope_is_config_root(root, &self.path, self.path_provided)
    }

    /// Whether the walk reads the project's ordinary roots beside the path
    /// (§FS-check.1.3.6, §AR-lsp.5.1.1), for a project at `root` that does
    /// or does not declare `[workspace]`.
    pub(super) fn resolution_wide(&self, root: &Path, workspace_declared: bool) -> bool {
        match self.selection {
            Selection::Check => !self.names_root(root),
            Selection::Editor => !workspace_declared && !self.names_root(root),
            Selection::Discovery | Selection::Inspection | Selection::Project => false,
        }
    }

    /// Whether the run's root is the explicit folder an editor named, where no
    /// config governs it (§FS-lsp.2.2.1).
    pub(super) fn anchors_zero_config(&self) -> bool {
        self.selection == Selection::Editor && self.path_provided && self.path.is_dir()
    }
}

/// Whether the requested scope *is* the config root — the scope `[scan] include`
/// governs, and therefore the only one `grund check --full` can widen
/// (§FS-check.1.3.6). It is also what decides a workspace-wide run
/// (§FS-workspace.5): both questions are "did the caller ask for the whole
/// project, however they spelled it?".
pub(crate) fn scope_is_config_root(root: &Path, path: &Path, path_provided: bool) -> bool {
    !path_provided
        || std::fs::canonicalize(path)
            .map(|path| path == root)
            .unwrap_or(false)
}

impl Run {
    /// §AR-config.1.5: the run one invocation makes of the project at `root`,
    /// its reports spelled from `cli_base`. Built by the loaders `open()` calls
    /// and nowhere else; `resolution_wide` is settled once the project is read.
    pub(super) fn of(root: PathBuf, cli_base: PathBuf, invocation: &Invocation) -> Self {
        Self {
            cli_base,
            location_base: root.clone(),
            root,
            config_file: None,
            redundant_config_file: None,
            found_no_config: false,
            scope: RunScope {
                resolution_wide: false,
                ..invocation.scope.clone()
            },
            workspace: RunWorkspace::default(),
            warnings: Vec::new(),
            path_base: invocation.path_base,
            buffers: invocation.buffers.clone(),
            spellings: Spellings::default(),
        }
    }

    /// This run as the managed-block render reads it: without its
    /// `--require-grounding`, so `check` holds a block to the bytes `grund init`
    /// writes from the config alone (§FS-check.3.5). A copy for the render;
    /// the run in use keeps every scope field it was built with.
    pub(crate) fn as_written(&self) -> Self {
        let mut run = self.clone();
        run.scope.require_grounding = false;
        run
    }

    /// The invocation a workspace member of this run is loaded under: the
    /// run's classification, `--full`, `--require-grounding`, `--path-base`
    /// and buffers, but neither its path's resolution scope nor its
    /// `cover --lines` ranges, which are the root's (§AR-scanner.2.4.2,
    /// §FS-check.1.3, §FS-check.3.5).
    pub(crate) fn members(&self) -> Invocation {
        Invocation {
            path: self.root.clone(),
            path_provided: false,
            selection: Selection::Project,
            scope: RunScope {
                full: self.scope.full,
                classify_citation_sources: self.scope.classify_citation_sources,
                require_grounding: self.scope.require_grounding,
                ..RunScope::default()
            },
            path_base: self.path_base,
            buffers: self.buffers.clone(),
            cli_base: None,
        }
    }

    /// A run rooted at `root` that has decided nothing yet: the façade a test
    /// states without a config file (§AR-config.5), under the caller's
    /// `--path-base` (§FS-cli.3.4).
    #[cfg(test)]
    pub(crate) fn at(root: PathBuf) -> Self {
        Self::of(
            root.clone(),
            root.clone(),
            &Invocation::new(&root, false, Selection::Project),
        )
    }
}
