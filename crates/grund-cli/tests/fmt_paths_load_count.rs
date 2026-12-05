//! The cost half of grund#1500: `grund fmt` over N named files is one run over one load of its
//! project, never N (§FS-fmt.1.1, §AR-resolver.3.5). For 1, 2 and 52 named notes of a project of
//! 20 declarations and 60 notes, each run makes exactly one workspace load, as many configuration
//! resolutions as the one-file run, and as many file reads as the one-file run plus at most two per
//! added file; the one-file run still reads every file of the project, which is the complete-model
//! guard of §FS-fmt.7.4 that the shared load pays for once.
//!
//! The counts come from the observers only the `test-workspace-load-count` feature compiles in, so
//! a build without it ignores these tests, naming the feature (§AR-ci.3.3), and they are read from
//! this test executable re-spawned into the CLI's entry, never from `CARGO_BIN_EXE_grund`, which a
//! featureless build can re-link (§AR-ci.3.3.1). The file-read observer is the third counter the
//! feature compiles in (§AR-ci.3.3): `GRUND_TEST_FILE_READ_LOG` names a file that gets one line per
//! read of a file's text, the path the read was given.
//!
//! Both tests are red until #1500: today the 2- and 52-path runs exit `2` with
//! `error: fmt takes at most one path argument`, and no build writes the file-read log yet.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

#[path = "support/temporary_root.rs"]
mod temporary_root;
use temporary_root::TemporaryRoot;

/// The child test the re-spawned executable runs, by its full libtest name.
const CHILD: &str = "fmt_paths_observed_child";
/// The CLI arguments the child runs, one per line; absent, the child is a no-op.
const ARGS: &str = "GRUND_FMT_PATHS_OBSERVED_ARGS";
const DECLARATIONS: usize = 20;
const NOTES: usize = 60;
/// How many notes each observed run names.
const NAMED: [usize; 3] = [1, 2, 52];

/// A version-2 project like the reproducer's: declarations in `docs/fs`, notes in `docs/notes`
/// that declare nothing and each carry one trigger, so every note has a pending rewrite. The
/// observers' logs sit beside the project, outside anything it scans.
struct Project {
    root: TemporaryRoot,
}

impl Project {
    fn new(name: &str) -> Self {
        let root = TemporaryRoot::new(&std::env::temp_dir(), &format!("grund-1500-{name}"));
        let project = Self { root };
        project.write(
            "grund.toml",
            "grund_config_version = 2\nproject_name = \"fixture\"\n\n\
             [schema.kinds.FS]\nfolders = [\"docs/fs\"]\nindex = false\n",
        );
        for n in 1..=DECLARATIONS {
            project.write(
                &format!("docs/fs/FS-item-{n}.md"),
                &format!("# FS-item-{n}: Item {n}\n\nItem {n} text.\n"),
            );
        }
        for n in 1..=NOTES {
            let k = n % DECLARATIONS + 1;
            project.write(
                &format!("docs/notes/note-{n}.md"),
                &format!("# Note {n}\n\nThis note applies $$FS-item-{k} and \u{a7}FS-item-{k}.\n"),
            );
        }
        fs::create_dir_all(project.root.join("logs")).expect("create the logs folder");
        let status = Command::new("git")
            .args(["init", "-q", "."])
            .current_dir(project.path())
            .status()
            .expect("run git init");
        assert!(status.success(), "git init failed");
        project
    }

    /// The project's config root, where every run starts.
    fn path(&self) -> PathBuf {
        self.root.join("project")
    }

    /// Where the observers of the run naming `named` notes log `what`.
    fn log(&self, named: usize, what: &str) -> PathBuf {
        self.root.join(format!("logs/{named}.{what}"))
    }

    fn write(&self, relative: &str, content: &str) {
        let path = self.path().join(relative);
        fs::create_dir_all(path.parent().expect("a parent")).expect("create the parent");
        fs::write(path, content).expect("write the fixture");
    }

    /// Every file of the project a whole run reads: each declaration and each note.
    fn files(&self) -> Vec<String> {
        (1..=DECLARATIONS)
            .map(|n| format!("docs/fs/FS-item-{n}.md"))
            .chain((1..=NOTES).map(|n| format!("docs/notes/note-{n}.md")))
            .collect()
    }
}

/// What one observed `grund fmt <the first `named` notes> --check` did.
struct Observed {
    named: usize,
    output: Output,
    loads: usize,
    resolutions: usize,
    reads: Vec<String>,
}

impl Observed {
    fn shown(&self) -> String {
        format!(
            "fmt over {} notes: exit {:?}, stderr {:?}",
            self.named,
            self.output.status.code(),
            String::from_utf8_lossy(&self.output.stderr)
        )
    }
}

/// Runs `grund fmt` over the first `named` notes, `--check`, in this test executable re-spawned
/// into the CLI's entry, every observer logging to a file of its own (§AR-ci.3.3.1).
fn run_observed(project: &Project, named: usize) -> Observed {
    let log = |what: &str| project.log(named, what);
    let (load_log, resolution_log, read_log) = (log("loads"), log("resolutions"), log("reads"));
    let mut cli_args = vec!["fmt".to_owned()];
    cli_args.extend((1..=named).map(|n| format!("docs/notes/note-{n}.md")));
    cli_args.push("--check".to_owned());
    let mut command = Command::new(std::env::current_exe().expect("this test executable"));
    // One test thread, so libtest names the child before running it and the header it writes
    // ahead of the CLI's stdout is exactly the one taken off below.
    command
        .args(["--exact", CHILD, "--nocapture", "--test-threads=1"])
        .args(["--format=pretty", "--color=never"])
        .env(ARGS, cli_args.join("\n"))
        .env("GRUND_TEST_WORKSPACE_LOAD_LOG", &load_log)
        .env("GRUND_TEST_CONFIG_RESOLUTION_LOG", &resolution_log)
        .env("GRUND_TEST_FILE_READ_LOG", &read_log)
        .current_dir(project.path());
    let mut output = command.output().expect("run the observed child");
    let header = format!("\nrunning 1 test\ntest {CHILD} ... ");
    assert!(
        output.stdout.starts_with(header.as_bytes()),
        "the re-spawned child did not open with libtest's header {header:?}; status {:?}, \
         stdout {:?}, stderr {:?}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    output.stdout.drain(..header.len());
    Observed {
        named,
        output,
        loads: loads(&load_log),
        resolutions: resolutions(&resolution_log),
        reads: reads(&read_log),
    }
}

/// Reads the workspace-load observer's log. Only a test ignored without
/// `test-workspace-load-count` may call this: without the feature nothing writes the log, and an
/// unwritten log reads as zero loads (§AR-ci.3.3).
fn loads(path: &Path) -> usize {
    fs::read_to_string(path).unwrap_or_default().lines().count()
}

/// Reads the configuration-resolution observer's log, one line per entry of `open()`; the same
/// rule as [`loads`] (§AR-ci.3.3).
fn resolutions(path: &Path) -> usize {
    fs::read_to_string(path).unwrap_or_default().lines().count()
}

/// Reads the file-read observer's log, one line per read of a file's text, each the path the read
/// was given; the same rule as [`loads`] (§AR-ci.3.3).
fn reads(path: &Path) -> Vec<String> {
    fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

/// Every observed run, in the order of [`NAMED`], each first held to the exit code of a dry run
/// with something to rewrite, so a refused run fails here, quoting its refusal.
fn observed_runs(name: &str) -> (Project, Vec<Observed>) {
    let project = Project::new(name);
    let runs: Vec<Observed> = NAMED
        .iter()
        .map(|&named| run_observed(&project, named))
        .collect();
    for run in &runs {
        assert_eq!(run.output.status.code(), Some(1), "{}", run.shown());
    }
    (project, runs)
}

/// §AR-resolver.3.5: one workspace load however many files are named, and the configuration
/// resolved as often as for one file, never once more per path.
#[test]
#[cfg_attr(
    not(feature = "test-workspace-load-count"),
    ignore = "reads the workspace-load and configuration-resolution observers; run with --features grund/test-workspace-load-count"
)]
#[cfg_attr(
    feature = "test-workspace-load-count",
    ignore = "red until #1500 grund fmt takes several paths over one load; implement removes this"
)]
fn fmt_over_several_paths_loads_once_and_resolves_each_config_once() {
    let (_project, runs) = observed_runs("loads");
    for run in &runs {
        assert_eq!(
            run.loads,
            1,
            "{}: {} workspace loads",
            run.shown(),
            run.loads
        );
    }
    let one = runs[0].resolutions;
    assert!(
        one > 0,
        "the one-file run resolved no configuration, so nothing observed it"
    );
    for run in &runs[1..] {
        assert_eq!(
            run.resolutions,
            one,
            "{}: {} configuration resolutions against {one} for one file (§AR-resolver.3.5)",
            run.shown(),
            run.resolutions
        );
    }
}

/// §AR-resolver.3.5, §FS-fmt.7.4: the one-file run reads every file of the project, and each
/// added file costs at most two more reads, never another project's worth.
#[test]
#[cfg_attr(
    not(feature = "test-workspace-load-count"),
    ignore = "reads the file-read observer; run with --features grund/test-workspace-load-count"
)]
#[cfg_attr(
    feature = "test-workspace-load-count",
    ignore = "red until #1500 grund fmt takes several paths over one load and GRUND_TEST_FILE_READ_LOG is written; implement removes this"
)]
fn fmt_over_several_paths_reads_the_project_once() {
    let (project, runs) = observed_runs("reads");
    let one = &runs[0].reads;
    let unread: Vec<String> = project
        .files()
        .into_iter()
        .filter(|file| !one.iter().any(|read| Path::new(read).ends_with(file)))
        .collect();
    assert!(
        unread.is_empty(),
        "the one-file run's read log holds {} lines and misses {} of the project's {} files, \
         first {:?}: a run that writes needs the whole declaration set (§FS-fmt.7.4)",
        one.len(),
        unread.len(),
        project.files().len(),
        unread.first()
    );
    for run in &runs[1..] {
        let bound = one.len() + 2 * (run.named - 1);
        assert!(
            run.reads.len() <= bound,
            "{}: {} reads against {} for one file; at most {bound} (§AR-resolver.3.5)",
            run.shown(),
            run.reads.len(),
            one.len()
        );
    }
}

/// The re-spawned child: with its arguments set it runs the CLI's entry in this process and exits
/// with the CLI's own code, before libtest writes a result line; without them it passes having
/// done nothing (§AR-ci.3.3.1).
#[cfg(feature = "test-workspace-load-count")]
#[test]
fn fmt_paths_observed_child() {
    use std::io::Write;
    use std::process::ExitCode;

    let Some(args) = std::env::var_os(ARGS) else {
        return;
    };
    let args = args.to_str().expect("observed CLI arguments are UTF-8");
    let code = grund::main_entry_from_args(args.split('\n').map(String::from).collect());
    std::io::stdout().flush().expect("flush the CLI's stdout");
    // `ExitCode` has no stable accessor or exit; the CLI's codes are all `u8`s.
    let status = (0..=u8::MAX)
        .find(|&status| ExitCode::from(status) == code)
        .expect("the CLI exits with a u8 code");
    std::process::exit(i32::from(status));
}
