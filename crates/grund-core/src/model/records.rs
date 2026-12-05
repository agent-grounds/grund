use std::collections::BTreeMap;
use std::path::PathBuf;

use super::conflict_block::ConflictBlock;
use super::e2e::E2eCase;
use super::failure_names::FailureNames;
use super::file_record::FileRecords;
use super::front_matter::{FrontMatterField, FrontMatterSlice};
use super::headings::{
    NearMissHeading, RelativeSectionParent, SectionHeadingOutsideDeclaration, UnmarkedHeading,
};
use super::line_owners::FileLineOwnership;
use super::patterns::{GlobCitation, OffFormatCitation};
use super::section_lock::SectionLockFile;
use super::stub_resolution::StubResolution;
use super::unread_roots::RootRow;
use super::values::{
    DeclarationSource, EmbeddedValueRoot, InvalidValueSite, ValueBinding, ValueComponent,
};

pub use super::id::Id;

/// One declaration site discovered by the scanner: a `# <ID>: …` heading in a
/// Markdown file or an inline declaration in a code doc-comment
/// (§AR-scanner.2.1, §AR-scanner.4), with its section body map
/// (§AR-scanner.2.2) and, for stub headings, the inline-home path it points at
/// (§FS-show.2.3, §FS-declarations.checks.broken-stub).
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct Declaration {
    pub id: Id,
    /// Source spelling is presentation, separate from the public identity
    /// record (§FS-config.3.2.8). Absent for synthetic declarations.
    pub(crate) authored_id: Option<String>,
    pub file: PathBuf,
    pub line: usize,
    pub heading_level: usize,
    pub sections: BTreeMap<String, SectionInfo>,
    /// Every later heading that claimed a section path `sections` already holds,
    /// in file order, narrowed to the ones inside this declaration's own body
    /// span (§AR-scanner.2.2.3).
    ///
    /// Nothing *resolves* through it: a `§<ID>.<path>` citation, the completion
    /// candidates, and §FS-declarations.checks.section-heading-level all read the map. It exists for the two
    /// commands that have to say the coordinate is ambiguous — §FS-declarations.checks.duplicate-section
    /// names each colliding line, and §FS-show.2.2.2 refuses a query for a path
    /// it holds. `--toc` reads neither: it re-scans the source, which is what
    /// §FS-show.2.2.2 exempts it for.
    pub duplicate_sections: Vec<(String, SectionInfo)>,
    pub is_stub: bool,
    pub defined_in: Option<PathBuf>,
    /// On a stub, the verdict the scan reached on its target once the walk was
    /// done (§AR-scanner.4.6): whether the target is missing, not read, lacking the
    /// ID, or which records of it the stub points at. `None` on every other
    /// declaration. Every command reads it rather than the target
    /// (§FS-declarations.stubs.verdict).
    pub(crate) stub_resolution: Option<StubResolution>,
    pub e2e_case: Option<E2eCase>,
    /// Heading text after `<ID>:` — the one-line title an author wrote
    /// (§AR-scanner.2.1). `None` when the heading carries no `: <text>` tail, or
    /// when the heading is a stub link (`# <ID>: [<text>](<path>)`), whose tail
    /// is a path, not a title.
    pub title: Option<String>,
    /// The declaration's body line span (1-indexed, inclusive), §AR-scanner.2.4.1:
    /// in Markdown it runs from the declaration heading to the line before the
    /// next same-or-higher heading (or end of file); in a source file it is
    /// bounded by the comment/docstring block, capped before the next
    /// declaration in a multi-ID block. A stub heading and an `E2E` case span
    /// their single declaration line only. Used to classify a citation's citing
    /// side (its `enclosing_declaration`) and shared with `grund cover` /
    /// §RM-gap-report.
    pub body_start: usize,
    pub body_end: usize,
    /// Whether authored non-whitespace text follows the declaration heading in
    /// its body. This is derived from the scanner's input bytes, so editor
    /// overlays and disk scans share one predicate (§FS-lsp.1.1, §FS-rules.9).
    pub body_has_content: bool,
    /// Exact source metadata for catalog consumers. Ordinary Markdown and
    /// source declarations carry `Text`; home JSON members retain both their
    /// member slice and key span (§FS-values.2.2.2, §FS-values.6.2).
    pub source: DeclarationSource,
    /// `Some(true)` for a valid opted-in value declaration, `Some(false)` for
    /// a readable declaration with invalid value grammar, and `None` for an
    /// ordinary declaration (§FS-values.2, §FS-values.5.1).
    pub value_valid: Option<bool>,
    /// The front-matter field, on a declaration whose kind declares it and that
    /// is no stub (§FS-fields.front-matter); `None` everywhere else.
    pub(crate) front_matter: Option<FrontMatterField>,
}

impl Declaration {
    /// The first proper prefix of `path` that this declaration's section map
    /// lacks, where `path` bears a name: what makes the section an orphan
    /// (§FS-declarations.checks.orphan-section). `None` for a numeric path, which
    /// needs no parent recorded, and for a path whose every prefix is. The
    /// orphan-section check reports it, and the parent pass refuses an orphan as a
    /// relative heading's parent, so the two never disagree on which is one.
    pub(crate) fn missing_section_prefix(&self, path: &str) -> Option<String> {
        let parts = path.split('.').collect::<Vec<_>>();
        if !super::named_section_path(path) {
            return None;
        }
        (1..parts.len())
            .map(|end| parts[..end].join("."))
            .find(|prefix| !self.sections.contains_key(prefix))
    }
}

/// One numeric or explicitly named subsection heading recorded inside a
/// declaration (§AR-scanner.2.2): the heading text used for anchors, plus the
/// source line and Markdown heading level used by the section-depth checker
/// (§FS-declarations.checks.section-heading-level).
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct SectionInfo {
    pub title: String,
    pub line: usize,
    pub heading_level: usize,
    pub value: Option<ValueComponent>,
    /// Present only when this existing numeric section carries the exact
    /// embedded-value suffix. The section remains the catalog identity; this
    /// metadata records authority without synthesizing a declaration
    /// (§FS-values.2.4, §FS-values.6.1).
    pub value_root: Option<EmbeddedValueRoot>,
    /// Written as a relative heading, `.<component>` under its parent, so its
    /// path is the canonical one the parent supplied (§FS-terms.terms.1).
    pub relative: bool,
    /// Its slice where the entry lies in the front matter rather than under a
    /// heading, `heading_level` then 0 (§FS-fields.front-matter.coordinates).
    pub(crate) front_matter: Option<FrontMatterSlice>,
    /// The last line of a value source's element slice, where the entry is a
    /// component of a JSON or YAML member rather than a heading, kept for a valid
    /// and an invalid element alike (§FS-values.2.2.2, §FS-list.3.4.span).
    pub(crate) value_end: Option<usize>,
}

impl SectionInfo {
    /// Whether this heading is a marked root's, the one question every semantic
    /// title reader asks before it drops the tag (§FS-values.6.1).
    pub fn marked(&self) -> bool {
        self.value_root
            .as_ref()
            .is_some_and(EmbeddedValueRoot::marked)
    }

    /// Whether the entry is a front-matter coordinate rather than a heading of the
    /// body, and so no chapter (§FS-fields.front-matter.coordinates).
    pub(crate) fn in_front_matter(&self) -> bool {
        self.front_matter.is_some()
    }
}

/// One citation site: an `<ID>[.<section>]` token, optionally `§`-prefixed, or
/// a uniquely owned local section spelling promoted to the same graph edge
/// (§AR-scanner.2.3, §AR-scanner.2.4). `has_marker` drives strict-mode
/// filtering (§FS-config.3.1) and is what `grund fmt` upgrades a bare token
/// from (§FS-fmt.2.2).
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Citation {
    pub namespace: Option<String>,
    pub id: Id,
    pub section: Option<String>,
    pub file: PathBuf,
    pub line: usize,
    pub column: usize,
    pub has_marker: bool,
    /// Written in the number-only shorthand (§FS-check.1.2). The scanner's
    /// resolution pass has already rewritten `id` to the canonical declaration
    /// when exactly one matched (§AR-scanner.2.6.6), so this flag is what
    /// distinguishes a resolved shorthand from a full citation — and the only
    /// thing that has to: every graph consumer deliberately ignores it and reads
    /// `id`. When `id.slug` is still `None` the shorthand resolved to zero or
    /// several declarations.
    pub shorthand: bool,
    /// Written as a declaration-local numeric section path such as `<§>2.1`.
    /// The scanner has already resolved `id` to the uniquely enclosing
    /// declaration, so graph consumers read this as an ordinary edge; only the
    /// checker and formatter inspect the flag to require canonical storage
    /// (§FS-check.3.24, §AR-scanner.2.4).
    pub local_section: bool,
    /// Whether `grund fmt` may canonicalize this noncanonical citation in place:
    /// a number-only shorthand or a local section spelling. It is `false` inside
    /// inline code, a Markdown link destination, or a runtime string literal,
    /// the contexts §FS-fmt.2.3 forbids every rewrite from touching. The site is
    /// still a citation in every other sense. For number-only shorthand, the
    /// flag also withholds the §FS-check.3.13.1 error that names
    /// `grund fmt --write`, so `check` never demands an edit the formatter
    /// refuses to make. It is always `true` for canonical citations.
    pub shorthand_rewritable: bool,
    /// Whether this shorthand is glued to a second number — `§SPEC-001→SPEC-003`
    /// — which makes it a numeral in a run rather than a citation, and forbids
    /// `grund fmt` from expanding it (§FS-fmt.2.4.1). Distinct from
    /// `shorthand_rewritable` because the two reach different verdicts: an
    /// illustration in inline code wants no edit and earns no finding, while a
    /// run needs one and earns §FS-check.3.15. Always `false` when `shorthand`
    /// is `false`.
    pub numeric_run: bool,
    pub text: String,
    /// The comment block this citation sits in, when that block is an inline
    /// citation site (§FS-inline-citation-style.1). `None` outside a comment
    /// block, in Markdown, in a block that declares an ID — and in a **doc
    /// comment**: `///`, `//!`, `/** … */`, a docstring, or a comment a position
    /// language puts right above a definition is documentation, not a note, so
    /// it is no site and carries no budget, style, or layout
    /// (§FS-inline-citation-style.1.1).
    pub inline_site: Option<InlineCitationSite>,
    /// The resolved *citing* kind for this site (§AR-scanner.2.4.2): the kind of
    /// the enclosing declaration, else the file's unique kind home, else the
    /// homeless kind (`code` by default, §FS-config.3.9.2). Drives the citation-direction
    /// checks (§FS-config.3.9, §AR-checker.2.9, §AR-checker.2.10).
    pub source_kind: String,
    /// The nearest preceding declaration whose body range contains this site
    /// (§AR-scanner.2.4.3), or `None` when the site sits in no declaration body.
    /// Lets the obligation pass ask "does this declaration cite the target?" as
    /// a lookup rather than a re-scan, and is the `from` half of the `cites` edge
    /// `cover` and `refs` publish (§FS-cover.3.2).
    ///
    /// Only a run that performs the citing-side post-pass fills this and
    /// [`Citation::enclosing_section`]: `check`, the LSP snapshot, `cover` and
    /// `refs` do; `list`, `show`, `fmt`, completions, `sizes` and `batch` skip it
    /// and leave both `None` (§AR-scanner.2.4.2).
    pub enclosing_declaration: Option<Id>,
    /// The nearest **accepted** section path containing this physical site,
    /// numbered and named alike — `"1"` under `## 1. Inputs`, `"terms"` under
    /// `## terms: Terms` — recorded by the scanner without knowing any rule
    /// vocabulary (§AR-scanner.2.4.4, §FS-rules.5.1). `None` where no accepted
    /// section contains the site, which includes a declaration's lead above its
    /// first section; a duplicate or rejected path owns no site
    /// (§FS-cover.3.2).
    pub enclosing_section: Option<String>,
}

/// A configured-marker-plus-digit token deferred until declaration body spans
/// are known (§FS-check.1.1.8, §AR-scanner.2.3). Supported numeric paths
/// with one enclosing declaration are promoted to [`Citation`]; unsupported or
/// ownerless forms stay here so the checker can diagnose them without inventing
/// a graph target (§AR-scanner.2.4).
#[derive(Clone, Debug)]
pub(crate) struct LocalSectionCitationCandidate {
    pub(crate) text: String,
    pub(crate) section: Option<String>,
    pub(crate) file: PathBuf,
    pub(crate) line: usize,
    pub(crate) column: usize,
    pub(crate) rewritable: bool,
    pub(crate) inline_site: Option<InlineCitationSite>,
    pub(crate) source_kind: String,
    pub(crate) enclosing_declaration: Option<Id>,
    pub(crate) enclosing_section: Option<String>,
}

/// A marker-prefixed token the configured grammar rejected, retained during
/// the same file scan until the project catalog can prove it names an exact
/// persisted declaration (§FS-check.1.1.1, §FS-config.3.2.6).
#[derive(Clone, Debug)]
pub(crate) struct LegacyCitationCandidate {
    pub(crate) namespace: Option<String>,
    pub(crate) tail: String,
    pub(crate) file: PathBuf,
    pub(crate) line: usize,
    pub(crate) column: usize,
    pub(crate) inline_site: Option<InlineCitationSite>,
    pub(crate) inline_block_lines: Option<std::sync::Arc<[String]>>,
    /// The ID the heading on this line declares, which the candidate cannot cite
    /// (§AR-scanner.2.3).
    pub(crate) declares: Option<Id>,
    pub(crate) source_kind: String,
    pub(crate) enclosing_declaration: Option<Id>,
    pub(crate) enclosing_section: Option<String>,
}

/// The enclosing source-comment citation site for one citation
/// (§FS-inline-citation-style.1, §FS-inline-citation-style.2.3). Markdown
/// citations and citations outside recognized comment blocks carry `None`, and
/// so does a citation in a **doc comment**: what a language calls documentation
/// is not an inline note, so its block is not a site
/// (§FS-inline-citation-style.1.1). Such a citation still resolves and is still
/// checked for everything else — dangling, direction, grounding, shorthand.
#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[non_exhaustive]
pub struct InlineCitationSite {
    pub first_line: usize,
    pub last_line: usize,
    /// Width of the site's longest line in **characters** — Unicode scalar
    /// values, one column each (§FS-inline-citation-style.2.3.2). Not the byte
    /// length, and not the display width: `é`, `—`, and the `§` marker itself
    /// cost one column apiece, and so does a tab
    /// (§DF-note-columns-are-characters). This is a different measure from the
    /// byte-addressed start column a `Citation` records (§AR-scanner.3); the
    /// two agree only on a line of pure ASCII.
    pub max_columns: usize,
    /// Each physical line's width by §FS-inline-citation-style.2.3.2, in source
    /// order: entry `i` belongs to `first_line + i` (§AR-scanner.3.1).
    /// Shared across the block's sites and citations so retaining the complete
    /// measurements for §FS-inline-citation-style.4.1 costs one allocation.
    pub line_columns: std::sync::Arc<[usize]>,
    pub has_note: bool,
    /// The site's judged lines that deviate from
    /// `[reference] inline_note_layout` (§FS-inline-citation-style.3.3), 1-based
    /// and ascending. Judged is rule 1's set, not every line carrying a citation:
    /// the line that opens the note, and any later line that opens with a
    /// citation of its own.
    ///
    /// This is **what `check` will report**, never an independent survey of the
    /// tree. It is empty — and no line is classified — under the default
    /// `inline_note_layout = "any"`, under `inline_style = "citation-only"`,
    /// where no note is permitted and so none has a layout, and at
    /// `inline_note_layout_check = "off"`, where the verdicts would reach no
    /// channel (§FS-inline-citation-style.4.4). So the field costs a project only
    /// what it asked for: until it configures a layout and gates it, no line is
    /// tokenized or classified on its account (§AR-scanner.3.2). A consumer that
    /// wants the deviations of a tree whose gate is `off` is asking a different
    /// question and has to gate it, or classify the lines itself — reading an
    /// empty list here is not evidence that the tree conforms.
    pub layout_violations: Vec<usize>,
}

/// One file two in-tree names read differently (§FS-scan.checks.reading-conflict): its names in
/// listing order, and the readings they name in the same order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ReadingConflict {
    pub(crate) names: Vec<PathBuf>,
    pub(crate) readings: Vec<String>,
}

impl ReadingConflict {
    /// `a and b`, or `a, b and c`: how a refusal lists its names and readings, in `check` and in
    /// `fmt` alike.
    pub(crate) fn joined(items: &[String]) -> String {
        match items.split_last() {
            Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
            Some((last, _)) => last.clone(),
            None => String::new(),
        }
    }
}

/// A link listed first whose reading moved (§FS-scan.checks.reading-moved).
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ReadingMove {
    pub(crate) file: PathBuf,
    pub(crate) was: String,
    pub(crate) now: String,
}

/// Everything the scanner found in one tree walk — the catalog of
/// §FS-terms.terms.1: declarations grouped by ID (so duplicates surface,
/// §FS-declarations.checks.duplicate) and citations in encounter order. This
/// is the scanner's whole output; the checker (§AR-checker) consumes it without
/// re-reading files. It was `Findings` before §AR-system.2.2 took the glossary's
/// word, which kept the report item `Finding` apart from it (§FS-terms.terms.5).
#[derive(Clone, Default)]
#[non_exhaustive]
pub struct Catalog {
    pub declarations: BTreeMap<Id, Vec<Declaration>>,
    /// The files read under neither name (§FS-scan.checks.reading-conflict): verdicts derived once
    /// from the names, which live only in the run's one table, `Run.spellings` (§AR-scanner.1.8).
    pub(crate) reading_conflicts: Vec<ReadingConflict>,
    /// The links whose reading moved (§FS-scan.checks.reading-moved).
    pub(crate) reading_moves: Vec<ReadingMove>,
    /// The citations the walk found. A hygiene check reads these alone; a reader
    /// that asks what a declaration cites, or who cites an ID, reads [`Catalog::edges`].
    pub citations: Vec<Citation>,
    /// The citations a stub's target outside the walk lends the declaration the stub
    /// pairs with, once per target and each resolved (§FS-declarations.stubs.target.5,
    /// §AR-scanner.4.6). Never in `citations`, so no hygiene check sees the target.
    pub(crate) lent_citations: Vec<Citation>,
    /// Numeric and enabled named section headings that the line scan attached
    /// to a stale declaration context, then the body-span post-pass proved the
    /// declaration does not own (§FS-declarations.checks.section-outside-declaration).
    pub section_headings_outside_declarations: Vec<SectionHeadingOutsideDeclaration>,
    /// Markdown ATX headings owned by declaration bodies but carrying neither a
    /// declaration ID nor a section coordinate (§FS-declarations.checks.unmarked-heading,
    /// §AR-scanner.2.2.7). The scanner assigns the owner and a collision-free
    /// suggested coordinate before any checker consumes this list.
    pub unmarked_headings: Vec<UnmarkedHeading>,
    /// Well-formed relative headings with no usable parent one level up
    /// (§FS-declarations.checks.relative-section-parent): they declare nothing.
    pub relative_section_parents: Vec<RelativeSectionParent>,
    pub(crate) legacy_citation_candidates: Vec<LegacyCitationCandidate>,
    pub(crate) local_section_citation_candidates: Vec<LocalSectionCitationCandidate>,
    pub value_bindings: Vec<ValueBinding>,
    pub invalid_value_declarations: Vec<InvalidValueSite>,
    pub invalid_value_bindings: Vec<InvalidValueSite>,
    /// Every file the walk read successfully (§AR-scanner.1) — the universe the
    /// `[reference] require_grounding` check iterates over (§FS-check.3.6,
    /// §DF-require-grounding). Files that failed to read are not here; they are in
    /// the walk's `ScanError` list instead.
    pub scanned_files: Vec<PathBuf>,
    /// Every directory the walk descended into (§AR-scanner.1.10), scan roots
    /// included — the candidate set the unlisted-`[workspace]` rule of
    /// §FS-check.3.29 probes. Carried rather than judged here: the walk knows what
    /// it reached, and nothing about workspaces (§AR-workspace.1).
    pub walked_dirs: Vec<PathBuf>,
    /// The configured file roots the name rules kept out, and folder homes where neither pass
    /// read anything despite an eligible refused file, with the row that named each root
    /// (§FS-scan.checks.unread-scan-root).
    pub(crate) unread_roots: Vec<RootRow>,
    /// The files the walk reached only by a link whose target leaves the config root, as the
    /// walk recorded them (§FS-fmt.2.3.2): `fetch` asks it of the file it would write
    /// (§FS-fetch.links), so no link is resolved a second time.
    pub(crate) outside_root: std::collections::BTreeSet<PathBuf>,
    /// The names each of the walk's surviving failures also answered to, for the one
    /// question a narrowed run asks of them (§AR-scanner.1.entry, §FS-check.1.3.6).
    pub(crate) failure_names: FailureNames,
    /// Per-file heading and doc-comment structure, for the files a grounding
    /// unit finer than the file is asked of (§AR-scanner.2.7, §FS-check.3.6.2).
    /// Empty — and never collected — unless `ScanDemand` names a row (§AR-config.6.1).
    pub file_structure: BTreeMap<PathBuf, FileStructure>,
    /// `<§>`-escaped citation illustrations (§AR-scanner.2.5): the schematic
    /// `<§>[alias/]ID[.section]` shape the detection passes deliberately skip
    /// because the literal `<§>` does not end with the marker. Inert to every
    /// existing check; recorded only so the checker can flag one whose ID
    /// resolves to a real declaration — a likely bracketed live citation rather
    /// than an intended illustration (§FS-check.2.3.1, §AR-checker.2.11).
    pub escaped_citations: Vec<Citation>,
    /// Marked candidates read as patterns (§FS-check.1.1.11): no citation, only
    /// the site §FS-check.checks.glob-citation reports.
    pub(crate) glob_citations: Vec<GlobCitation>,
    /// Marked tokens of a configured kind that its format does not spell and
    /// nothing declares (§FS-check.1.1.12): no citation, only the site
    /// §FS-check.checks.off-format-citation reports.
    pub(crate) off_format_citations: Vec<OffFormatCitation>,
    /// Headings that open like a declaration and do not parse as one
    /// (§FS-declarations.checks.declaration-near-miss) — recorded where the scan already decided the line was
    /// not a declaration, so the rule costs one regex on heading-shaped lines
    /// rather than a second read of the tree.
    pub near_miss_headings: Vec<NearMissHeading>,
    /// The conflict blocks found where §FS-declarations.body.conflict.block looks,
    /// each with its owners, recorded by the file pass on every run (§AR-scanner.2.9):
    /// `check` reports each one and `fmt` refuses on any (§FS-fmt.7.4).
    pub(crate) conflict_blocks: Vec<ConflictBlock>,
    /// The owners of the line ranges a `cover --lines` run asked for, one entry
    /// per scanned file (§FS-cover.6, §AR-scanner.2.4.4). Empty — and never
    /// computed — unless `Config::owner_lines` is set.
    pub(crate) line_ownership: Vec<FileLineOwnership>,
    /// One record per scanned file, keyed by the path its declarations carry
    /// (§AR-scanner.2.8): what every command slices and reads its owners from,
    /// a stub's target the walk did not reach included (§AR-scanner.4.6).
    pub(crate) files: FileRecords,
    /// The section lock files under the config root, read beside the walk and
    /// never as a source (§FS-section-lock.file.shard).
    pub(crate) section_locks: Vec<SectionLockFile>,
}

impl Catalog {
    /// Every citation that is an edge of the graph: the walk's, then those a stub's
    /// target lends (§FS-declarations.stubs.target.5, §AR-scanner.4.6). `refs`, the
    /// counts, `unused`, the rules and the `[citations]` directions read these.
    pub(crate) fn edges(&self) -> impl Iterator<Item = &Citation> + '_ {
        self.citations.iter().chain(self.lent_citations.iter())
    }

    /// The same edges, to be rewritten in place: the cross-namespace shorthand pass
    /// resolves every edge once, lent or walked (§AR-scanner.2.6.6).
    pub(crate) fn edges_mut(&mut self) -> impl Iterator<Item = &mut Citation> + '_ {
        self.citations
            .iter_mut()
            .chain(self.lent_citations.iter_mut())
    }

    /// Drop each lent citation that names nothing once every edge is resolved: as in
    /// the scanned tree it counts for nothing, and the target reports nothing of its
    /// own (§FS-declarations.stubs.target.5).
    pub(crate) fn retain_lent(&mut self, keep: impl FnMut(&Citation) -> bool) {
        self.lent_citations.retain(keep);
    }
}

/// ID-query slice mode (§FS-show.1.6): each rung adds to the previous one —
/// `--brief` is heading + first paragraph; `Default` adds the rest of the lead
/// (cut at the first child section); `Toc` adds the nested section map; `Full`
/// adds every subsection body. `Outline` is an internal-only mode used by `Toc`
/// to collect the section map; the CLI does not expose it.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum ShowRenderMode {
    Brief,
    Default,
    Toc,
    Full,
    Outline,
}

#[non_exhaustive]
pub struct ShowSection {
    pub path: String,
    pub title: String,
    pub depth: usize,
}

/// What an ID query resolved to: the body text to print, the `path:line` it
/// came from, the section map (`--toc` only), and the pre-rendered JSON when
/// `--format json` was asked for (§FS-show.3, §FS-errors.5).
#[non_exhaustive]
pub struct ShowOutput {
    pub body: String,
    pub path: PathBuf,
    pub line: usize,
    pub json: Option<String>,
    pub sections: Vec<ShowSection>,
}

/// One Markdown heading outside a fence (§AR-scanner.2.7): its line, its level,
/// and its text without the leading `#`s, which is what a section finding quotes
/// back (§FS-check.3.6).
#[non_exhaustive]
#[derive(Clone)]
pub struct FileHeading {
    pub line: usize,
    pub level: usize,
    pub text: String,
}

/// One doc-comment block in a source file (§AR-scanner.2.7): its 1-indexed
/// inclusive line span, and whether its first line starts at column 0.
/// Indentation is the parse-free stand-in for "top-level item" that
/// §FS-check.3.6.2 reads at level 2 — it holds across Rust, Python, Java, Go, and
/// Kotlin without knowing any of them (§FS-non-goals.3).
#[non_exhaustive]
#[derive(Clone)]
pub struct DocCommentBlock {
    pub start: usize,
    pub end: usize,
    pub indented: bool,
}

/// One file's grounding structure (§AR-scanner.2.7). A Markdown file fills
/// `headings` and a source file `doc_comments`; `total_lines` closes the last
/// subtree or block, which would otherwise have no end.
#[derive(Clone, Default)]
#[non_exhaustive]
pub struct FileStructure {
    pub headings: Vec<FileHeading>,
    pub doc_comments: Vec<DocCommentBlock>,
    pub total_lines: usize,
}
