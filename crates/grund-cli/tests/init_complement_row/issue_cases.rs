//! agent-grounds/grund#1502's cases. Once the complement lists places, the
//! Project map gives it a row, so its Citation directions bullet names those
//! places instead of placing them outside the map (§FS-init.2.3.5): case D
//! written directly, T titled, M migrated from a version-1 `[scan] include`, a
//! place holding another row's home, S under scoped guidance, and a block the
//! previous versions wrote, now outdated (§FS-init.2.3.7). Case N, with no
//! places, keeps `outside the Project map`, where it is true.

use std::fs;
use std::path::{Path, PathBuf};

use super::init_fixture::{manifest_dir, workdir};
use super::{
    COMPLEMENT_TITLE, MIGRATE_NOTE_WITH_BULLET, OUTSIDE_THE_MAP, agents, grund, map_rows, section,
    succeeds,
};

/// The issue's version-2 config less its complement row: `FS` and `AR` homes
/// under `docs/`, and the complement's one rule.
fn issue_v2(code: &str) -> String {
    format!(
        "grund_config_version = 2\nproject_name = \"grund-167\"\n\
         [schema.kinds.FS]\nfolders = [\"docs/fs\"]\nindex = false\n\
         [schema.kinds.AR]\nfolders = [\"docs/ar\"]\nindex = false\n\
         {code}[rules.citations.code]\nshould = [\"FS|AR\"]\n"
    )
}

/// The complement row of the issue's case D.
const CODE_FOLDERS: &str = "[schema.kinds.code]\nfolders = [\"src\", \"tests\"]\n";

/// The issue's case M: version 1, its `[scan] include` holding the homes.
const ISSUE_V1: &str = r#"grund_config_version = 1
project_name = "grund-167"
[reference]
strict = true
[id]
format = "{kind}-{slug}"
named_sections = true
[[kinds]]
kind = "FS"
folder = "docs/fs"
index = false
[[kinds]]
kind = "AR"
folder = "docs/ar"
index = false
[scan]
include = ["docs", "src", "tests"]
[citations.code]
should = ["FS|AR"]
"#;

/// Case D's bullet, and case T's: the places, without the title.
const FOLDERS_BULLET: &str =
    "- Each source file in **src/, tests/** that cites anything should cite FS or AR.";

/// The golden case whose `src/AGENTS.md` is case S, and its bullet before and
/// after #1502.
const SCOPED_CASE: &str = "tests/e2e/cases/init-scoped-guidance-complement-folders/repo";
const SCOPED_BULLET: &str =
    "- Each source file in **src/app/, src/lib/** that cites anything must cite FS.";
const SCOPED_BULLET_BEFORE: &str =
    "- Each source file outside the Project map (**code**) that cites anything must cite FS.";

/// The issue's tree under `config`: one declaration in each home, and one citing
/// source file each in `src/` and `tests/`.
fn issue_tree(name: &str, config: &str) -> PathBuf {
    let target = workdir(name);
    for dir in ["docs/fs", "docs/ar", "src", "tests"] {
        fs::create_dir_all(target.join(dir)).expect("create place");
    }
    fs::write(target.join("grund.toml"), config).expect("write grund.toml");
    fs::write(target.join("docs/fs/FS-a.md"), "# FS-a: A\n\nBody.\n").expect("write FS-a");
    fs::write(target.join("docs/ar/AR-b.md"), "# AR-b: B\n\nBody.\n").expect("write AR-b");
    fs::write(target.join("src/lib.rs"), "// cites \u{a7}FS-a\n").expect("write lib.rs");
    fs::write(target.join("tests/t.rs"), "// cites \u{a7}AR-b\n").expect("write t.rs");
    target
}

/// A copy of case S's tree, the golden case's `repo/`.
fn scoped_tree(name: &str) -> PathBuf {
    fn copy(from: &Path, to: &Path) {
        fs::create_dir_all(to).expect("create directory");
        for entry in fs::read_dir(from).expect("read fixture") {
            let entry = entry.expect("fixture entry");
            let path = entry.path();
            if path.is_dir() {
                copy(&path, &to.join(entry.file_name()));
            } else {
                fs::copy(&path, to.join(entry.file_name())).expect("copy fixture file");
            }
        }
    }
    let target = workdir(name);
    copy(&manifest_dir().join(SCOPED_CASE), &target);
    target
}

/// The bullets of `block`'s Citation directions.
fn bullets(block: &str) -> Vec<String> {
    section(block, "Citation directions")
        .into_iter()
        .filter(|line| line.starts_with("- "))
        .collect()
}

/// The one bullet of `block` that carries the issue's rule.
fn code_bullet(block: &str) -> String {
    let mut found: Vec<String> = bullets(block)
        .into_iter()
        .filter(|line| line.ends_with(" should cite FS or AR."))
        .collect();
    assert_eq!(found.len(), 1, "{block}");
    found.remove(0)
}

/// That no line of `block`'s Citation directions puts a file outside the map.
fn not_outside_the_map(block: &str) {
    let directions = section(block, "Citation directions");
    assert!(
        !directions.iter().any(|line| line.contains(OUTSIDE_THE_MAP)),
        "{directions:#?}"
    );
}

/// The `vN` of `block`'s version heading.
fn version(block: &str) -> u32 {
    let at = block.find("(block v").expect("a version heading") + "(block v".len();
    block[at..]
        .chars()
        .take_while(char::is_ascii_digit)
        .collect::<String>()
        .parse()
        .expect("a version number")
}

/// Case D: version 2, an untitled complement listing `src` and `tests`.
#[test]
#[ignore = "red until #1502 names the complement's places in its bullet; implement removes this"]
fn case_d_the_bullet_names_the_complements_folders() {
    let target = issue_tree("complement-subject-d", &issue_v2(CODE_FOLDERS));
    succeeds(&["init"], &target);
    let block = agents(&target);
    assert!(
        map_rows(&target).contains(&format!(
            "- [src/](src), [tests/](tests): {COMPLEMENT_TITLE}"
        )),
        "{block}"
    );
    assert_eq!(code_bullet(&block), FOLDERS_BULLET);
    not_outside_the_map(&block);
    succeeds(&["init", "--check"], &target);
    succeeds(&["check"], &target);
}

/// Case T: case D titled. The title stays in the map row, out of the bullet.
#[test]
#[ignore = "red until #1502 names the complement's places in its bullet; implement removes this"]
fn case_t_the_title_stays_out_of_the_bullet() {
    let titled =
        format!("{CODE_FOLDERS}[presentation.kinds.code]\ntitle = \"Sources and tests\"\n");
    let target = issue_tree("complement-subject-t", &issue_v2(&titled));
    succeeds(&["init"], &target);
    let block = agents(&target);
    assert!(
        map_rows(&target)
            .contains(&"- [src/](src), [tests/](tests): Sources and tests".to_string()),
        "{block}"
    );
    assert_eq!(code_bullet(&block), FOLDERS_BULLET);
    let directions = section(&block, "Citation directions");
    assert!(
        !directions
            .iter()
            .any(|line| line.contains("Sources and tests")),
        "{directions:#?}"
    );
}

/// Case M, the reported path: `init`, `config migrate --to 2 --write`, `init`.
/// Migration refuses nothing and says the bullet moves; `docs/` holds both
/// homes, so the bullet leaves their files out (§FS-config-migrate.5.3).
#[test]
#[ignore = "red until #1502 names the complement's places in its bullet and its migrate note; implement removes this"]
fn case_m_a_migrated_include_is_named_in_the_bullet() {
    let target = issue_tree("complement-subject-m", ISSUE_V1);
    succeeds(&["init"], &target);
    let migrate = succeeds(&["config", "migrate", "--to", "2", "--write"], &target);
    let report = String::from_utf8_lossy(&migrate.stderr);
    assert!(
        !report.contains("refused:"),
        "the migration refused: {report}"
    );
    assert!(
        report.lines().any(|line| line == MIGRATE_NOTE_WITH_BULLET),
        "{report}"
    );
    succeeds(&["init"], &target);
    let block = agents(&target);
    assert!(
        map_rows(&target).contains(&format!(
            "- [docs/](docs), [src/](src), [tests/](tests): {COMPLEMENT_TITLE}"
        )),
        "{block}"
    );
    assert_eq!(
        code_bullet(&block),
        "- Each source file in **docs/, src/, tests/** that no other row claims and that cites \
         anything should cite FS or AR."
    );
    not_outside_the_map(&block);
    succeeds(&["init", "--check"], &target);
    succeeds(&["check"], &target);
}

/// A version-2 complement place that holds another row's home: `docs` around
/// `docs/fs` and `docs/ar` (§FS-config-v2.schema.places.ownership).
#[test]
#[ignore = "red until #1502 names the complement's places in its bullet; implement removes this"]
fn a_place_holding_another_rows_home_leaves_its_files_out() {
    let code = "[schema.kinds.code]\nfolders = [\"docs\", \"src\"]\n";
    let target = issue_tree("complement-subject-holds", &issue_v2(code));
    succeeds(&["init"], &target);
    assert_eq!(
        code_bullet(&agents(&target)),
        "- Each source file in **docs/, src/** that no other row claims and that cites anything \
         should cite FS or AR."
    );
    succeeds(&["check"], &target);
}

/// Case N, the control: no complement places, no map row, and `outside the
/// Project map` is true. A guard: the same before #1502 and after it.
#[test]
fn case_n_without_places_the_bullet_stays_outside_the_map() {
    let target = issue_tree("complement-subject-n", &issue_v2(""));
    succeeds(&["init"], &target);
    let rows = map_rows(&target);
    assert!(
        !rows.iter().any(|row| row.ends_with(COMPLEMENT_TITLE)),
        "{rows:#?}"
    );
    assert_eq!(
        code_bullet(&agents(&target)),
        "- Each source file outside the Project map (**code**) that cites anything should cite FS \
         or AR."
    );
}

/// Case S: under scoped guidance the bullet lands in `src/AGENTS.md`, which has
/// no Project map, and names the places there too; the root's pointer still
/// names the row `code` (§FS-init.2.3.5).
#[test]
#[ignore = "red until #1502 names the complement's places in its bullet; implement removes this"]
fn case_s_the_scoped_bullet_names_the_places() {
    let target = scoped_tree("complement-subject-s");
    succeeds(&["init"], &target);
    let scoped = fs::read_to_string(target.join("src/AGENTS.md")).expect("read src/AGENTS.md");
    assert_eq!(bullets(&scoped), [SCOPED_BULLET.to_string()]);
    not_outside_the_map(&scoped);
    let pointers = section(&agents(&target), "Scoped guidance");
    assert!(
        pointers
            .iter()
            .any(|line| line == "- `src/AGENTS.md`: code"),
        "{pointers:#?}"
    );
}

/// §FS-init.2.3.7: case S with a rule kind renders the scoped pair's second
/// member, v50 before #1502. Written back as that release wrote it — the v50
/// heading in each file, the old bullet in `src/AGENTS.md` — every block is
/// outdated against v54 until one `grund init`.
#[test]
#[ignore = "red until #1502 moves the block to v51-v54; implement removes this"]
fn a_v50_block_under_complement_places_reads_outdated() {
    let target = scoped_tree("complement-subject-outdated");
    let config = fs::read_to_string(target.join("grund.toml")).expect("read grund.toml");
    let config =
        format!("{config}[schema.kinds.RULE]\nfolders = [\"docs/rules\"]\nform = \"rule\"\n");
    fs::write(target.join("grund.toml"), config).expect("write grund.toml");
    fs::create_dir_all(target.join("docs/rules")).expect("create docs/rules");
    succeeds(&["init"], &target);
    let files = [
        ("AGENTS.md", 3),
        ("docs/spec/AGENTS.md", 1),
        ("src/AGENTS.md", 1),
    ];
    for (file, _) in files {
        let path = target.join(file);
        let block = fs::read_to_string(&path).expect("read block");
        let old = block
            .replacen(&format!("(block v{})", version(&block)), "(block v50)", 1)
            .replace(SCOPED_BULLET, SCOPED_BULLET_BEFORE);
        fs::write(&path, old).expect("write the v50 block");
    }
    let check = grund(&["check"], &target);
    let stdout = String::from_utf8_lossy(&check.stdout);
    assert_eq!(
        check.status.code(),
        Some(1),
        "a v50 block is current: {stdout}"
    );
    for (file, line) in files {
        let finding = format!(
            "{file}:{line}: error: repo maintenance: outdated grund init block v50 — run \
             `grund init` to update to v54 (does not affect citation validity)"
        );
        assert!(
            stdout.lines().any(|seen| seen == finding),
            "{finding}\n{stdout}"
        );
    }
    assert_eq!(grund(&["init", "--check"], &target).status.code(), Some(1));
    succeeds(&["init"], &target);
    succeeds(&["init", "--check"], &target);
    succeeds(&["check"], &target);
}
