//! The trees and the runner the several-path `fmt` contracts share (§FS-fmt.1.1): each fixture
//! is built fresh under its own temporary root, so two runs that must agree start from the same
//! bytes, and a tree is compared by a snapshot of every file under it.
//!
//! Every fixture is a git repository with its own config at its root, so discovery stops there;
//! the configless one asserts that nothing above its root carries a config, since the
//! `discovers no config` line of §FS-cli.3.2 is only true there.

#![allow(dead_code)]

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Command;

#[path = "../../../crates/grund-cli/tests/support/temporary_root.rs"]
mod temporary_root;
use temporary_root::TemporaryRoot;

/// What one `grund` run gave.
#[derive(Debug, PartialEq, Eq)]
pub struct Run {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

impl Run {
    /// The path of every row on stdout, the text before its first `:`, in printed order.
    pub fn row_paths(&self) -> Vec<String> {
        self.stdout
            .lines()
            .map(|line| line.split(':').next().unwrap_or_default().to_owned())
            .collect()
    }

    /// The `--write` report's per-file lines, `  <path> (<count>)`, as (path, count).
    pub fn written(&self) -> BTreeMap<String, usize> {
        self.stdout
            .lines()
            .filter_map(|line| line.strip_prefix("  "))
            .filter_map(|line| {
                let (path, count) = line.rsplit_once(" (")?;
                Some((path.to_owned(), count.trim_end_matches(')').parse().ok()?))
            })
            .collect()
    }
}

/// One fixture tree, owned by its temporary root (§FS-repository-maintenance.4).
pub struct Tree {
    root: TemporaryRoot,
}

impl Tree {
    pub fn new(name: &str) -> Self {
        let root = TemporaryRoot::new(&std::env::temp_dir(), &format!("grund-1500-{name}"));
        Self { root }
    }

    /// The fixture root, where every run starts unless [`Tree::grund_in`] names another.
    pub fn path(&self) -> &Path {
        &self.root
    }

    pub fn write(&self, relative: &str, content: &str) {
        let path = self.root.join(relative);
        fs::create_dir_all(path.parent().expect("a parent")).expect("create the parent");
        fs::write(path, content).expect("write the fixture");
    }

    pub fn read(&self, relative: &str) -> String {
        fs::read_to_string(self.root.join(relative)).expect("read a fixture file")
    }

    pub fn git_init(&self, relative: &str) {
        let status = Command::new("git")
            .args(["init", "-q", "."])
            .current_dir(self.root.join(relative))
            .status()
            .expect("run git init");
        assert!(status.success(), "git init failed");
    }

    #[cfg(unix)]
    pub fn symlink(&self, relative: &str, target: &str) {
        std::os::unix::fs::symlink(target, self.root.join(relative)).expect("create a symlink");
    }

    /// `grund <args>` from the fixture root.
    pub fn grund(&self, args: &[&str]) -> Run {
        self.grund_in(".", args)
    }

    /// `grund <args>` from `relative` below the fixture root.
    pub fn grund_in(&self, relative: &str, args: &[&str]) -> Run {
        let output = Command::new(env!("CARGO_BIN_EXE_grund"))
            .args(args)
            .env("NO_COLOR", "1")
            .current_dir(self.root.join(relative))
            .output()
            .expect("run grund");
        Run {
            code: output.status.code().expect("grund exited with a status"),
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        }
    }

    /// Every file and link under the fixture root but `.git`, keyed by its `/`-joined path: a
    /// file by its bytes, a link by its target.
    pub fn snapshot(&self) -> BTreeMap<String, Vec<u8>> {
        let mut files = BTreeMap::new();
        collect(&self.root, &self.root, &mut files);
        files
    }
}

fn collect(root: &Path, dir: &Path, files: &mut BTreeMap<String, Vec<u8>>) {
    for entry in fs::read_dir(dir).expect("read a fixture directory") {
        let path = entry.expect("a fixture entry").path();
        if path.file_name().is_some_and(|name| name == ".git") {
            continue;
        }
        let relative = path
            .strip_prefix(root)
            .expect("under the root")
            .components()
            .map(|part| part.as_os_str().to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("/");
        let meta = fs::symlink_metadata(&path).expect("stat a fixture entry");
        if meta.file_type().is_symlink() {
            let target = fs::read_link(&path).expect("read a fixture link");
            files.insert(relative, target.to_string_lossy().into_owned().into_bytes());
        } else if meta.is_dir() {
            collect(root, &path, files);
        } else {
            files.insert(relative, fs::read(&path).expect("read a fixture file"));
        }
    }
}

/// The files two snapshots disagree on, by path.
pub fn changed(
    before: &BTreeMap<String, Vec<u8>>,
    after: &BTreeMap<String, Vec<u8>>,
) -> Vec<String> {
    let mut paths: Vec<String> = before.keys().chain(after.keys()).cloned().collect();
    paths.sort();
    paths.dedup();
    paths.retain(|path| before.get(path) != after.get(path));
    paths
}

const NOTES_CONFIG: &str = "grund_config_version = 2\nproject_name = \"notes\"\n\n\
                            [schema.kinds.FS]\nfolders = [\"docs/fs\"]\nindex = false\n";

/// A version-2 project: three declarations, four dirty notes over three folders, and a dirty
/// Rust file. No file links to a heading another file rewrites (§FS-fmt.7.1).
pub fn notes_project(name: &str) -> Tree {
    let tree = Tree::new(name);
    tree.write("grund.toml", NOTES_CONFIG);
    for n in 1..=3 {
        tree.write(
            &format!("docs/fs/FS-item-{n}.md"),
            &format!("# FS-item-{n}: Item {n}\n\nItem {n} text.\n"),
        );
    }
    for (file, item) in [
        ("notes/a", 1),
        ("notes/b", 2),
        ("notes/c", 3),
        ("other/d", 1),
    ] {
        tree.write(
            &format!("docs/{file}.md"),
            &format!("# Note {file}\n\nThis note applies $$FS-item-{item}.\n"),
        );
    }
    tree.write("src/lib.rs", "// Applies $$FS-item-2.\npub fn f() {}\n");
    tree.git_init(".");
    tree
}

/// The same notes in version 1, its CLI base asked for by `[output] relative_paths = false`
/// (§FS-config.3.6.1).
pub fn cli_base_project(name: &str) -> Tree {
    let tree = Tree::new(name);
    tree.write(
        "grund.toml",
        "grund_config_version = 1\n\n[scan]\ninclude = [\"docs\"]\n\n\
         [output]\nrelative_paths = false\n",
    );
    tree.write(
        "docs/fs/FS-001-alpha.md",
        "# FS-001-alpha: Alpha\n\nAlpha text.\n",
    );
    for file in ["notes/a", "notes/b", "other/d"] {
        tree.write(
            &format!("docs/{file}.md"),
            &format!("# {file}\n\nSee $$FS-001-alpha.\n"),
        );
    }
    tree.git_init(".");
    tree
}

/// grund#1500's linked case (§FS-fmt.6.3): `docs/FS-002-beta.md`'s heading holds a shorthand
/// the run expands, so its anchor moves, and `docs/heading-notes.md` links to that heading.
/// Those two are the only files with anything to rewrite.
pub fn linked_heading_project(name: &str) -> Tree {
    let tree = Tree::new(name);
    tree.write(
        "grund.toml",
        "grund_config_version = 1\n\n[scan]\ninclude = [\"docs\"]\n\n\
         [fmt.cross_refs]\nenabled = true\n",
    );
    tree.write(
        "docs/FS-001-alpha.md",
        "# FS-001-alpha: Alpha\n\nAlpha is the first thing.\n",
    );
    tree.write(
        "docs/FS-002-beta.md",
        "# FS-002-beta: Beta\n\nBeta builds on alpha.\n\n\
         ## 1. See \u{a7}FS-001\n\nBeta defers to alpha.\n",
    );
    tree.write(
        "docs/heading-notes.md",
        "# Heading notes\n\nThe shorthand heading: \u{a7}FS-002-beta.1\n",
    );
    tree.git_init(".");
    tree
}

/// grund#1500's version-1 folders: cross-references off unless `--cross-refs` asks, three
/// folders to format together and a fourth left alone.
pub fn cross_refs_project(name: &str) -> Tree {
    let tree = Tree::new(name);
    tree.write(
        "grund.toml",
        "grund_config_version = 1\nproject_name = \"v1\"\n\n[scan]\ninclude = [\"docs\"]\n\n\
         [fmt.cross_refs]\nenabled = false\n",
    );
    tree.write(
        "docs/fs/FS-001-alpha.md",
        "# FS-001-alpha: Alpha\n\nAlpha text.\n",
    );
    for folder in ["rules", "engines", "patents", "other"] {
        tree.write(
            &format!("docs/{folder}/{folder}.md"),
            &format!("# {folder}\n\nSee \u{a7}FS-001-alpha and $$FS-001-alpha.\n"),
        );
    }
    tree.git_init(".");
    tree
}

/// A version-1 workspace whose root and two members each hold a dirty note.
pub fn workspace(name: &str) -> Tree {
    let tree = Tree::new(name);
    tree.write(
        "grund.toml",
        "grund_config_version = 1\nproject_name = \"root\"\n\n[scan]\ninclude = [\"docs\"]\n\n\
         [workspace]\nmembers = [\"apps/api\", \"apps/web\"]\n",
    );
    tree.write("docs/FS-001-root.md", "# FS-001-root: Root\n\nRoot text.\n");
    tree.write("docs/index.md", "# Index\n\nSee $$FS-001-root.\n");
    for (member, id) in [("api", "FS-001-login"), ("web", "FS-001-page")] {
        tree.write(
            &format!("apps/{member}/grund.toml"),
            &format!(
                "grund_config_version = 1\nproject_name = \"{member}\"\n\n\
                 [scan]\ninclude = [\"docs\"]\n"
            ),
        );
        tree.write(
            &format!("apps/{member}/docs/{id}.md"),
            &format!("# {id}: {member}\n\nText.\n"),
        );
    }
    tree.write("apps/api/docs/a.md", "# API notes\n\nSee $$FS-001-login.\n");
    tree.write("apps/web/docs/b.md", "# Web notes\n\nSee $$FS-001-page.\n");
    tree.git_init(".");
    tree
}

/// A section-lock project (§FS-section-lock.write.rules): a root run adds the lock entry for
/// `FS-login.format.1`, a narrowed one leaves it, and `docs/notes.md` holds a trigger either
/// run marks.
pub fn lock_project(name: &str) -> Tree {
    let tree = Tree::new(name);
    tree.write(
        "grund.toml",
        "grund_config_version = 1\n\n[reference]\nstrict = true\n\n\
         [id]\nformat = \"{kind}-{slug}\"\nnamed_sections = true\n\n\
         [[kinds]]\nkind = \"FS\"\nfolder = \"docs/functional-spec\"\nindex = false\n\n\
         [fmt.cross_refs]\nenabled = false\n",
    );
    tree.write(
        "docs/functional-spec/FS-login.md",
        "# FS-login: Login\n\n## format: Formatting\n\n### .1: Username\n\n\
         Trim surrounding whitespace.\n",
    );
    tree.write(
        "docs/use.md",
        "# Use\n\nUsernames are trimmed (\u{a7}FS-login.format.1).\n",
    );
    tree.write("docs/notes.md", "# Notes\n\nSee $$FS-login.\n");
    tree.git_init(".");
    tree
}

/// A configured project, `proj`, beside a directory no config covers, `loose`; runs start from
/// the fixture root, which must have no config above it.
pub fn configless_beside_configured(name: &str) -> Tree {
    let tree = Tree::new(name);
    tree.write("proj/grund.toml", NOTES_CONFIG);
    tree.write(
        "proj/docs/fs/FS-item-1.md",
        "# FS-item-1: Item 1\n\nItem 1 text.\n",
    );
    tree.write(
        "proj/docs/notes/a.md",
        "# Note a\n\nThis note applies $$FS-item-1.\n",
    );
    tree.write("loose/x.md", "# Loose\n\nThis note applies $$FS-item-1.\n");
    tree.git_init("proj");
    let above =
        tree.path().ancestors().skip(1).find(|dir| {
            dir.join("grund.toml").is_file() || dir.join(".agents/grund.toml").is_file()
        });
    assert!(
        above.is_none(),
        "{} has a config above it, so `loose` discovers one; run with a TMPDIR outside every \
         grund project, as the gate does (TMPDIR=/var/tmp/grund-<issue>-tmp)",
        tree.path().display()
    );
    tree
}
