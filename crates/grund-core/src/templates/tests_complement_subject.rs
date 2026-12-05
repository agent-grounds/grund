//! Test module: the complement's Citation directions subject (§FS-init.2.3.5),
//! one case per row of its subject table. Once the complement lists places, the
//! Project map gives it a row, so its bullet names those places as the row labels
//! them, adds `that no other row claims and` where a place holds another row's
//! place, and leaves its title out; with no places it keeps
//! `outside the Project map (**code**[: title])` (§DF-complement-subject-names-its-places).
//! Fixture builders retain their temporary-root owner (§FS-repository-maintenance.4).

use super::*;
use crate::config::load_config;
use crate::testing::{test_root, write};

/// What follows the subject in every bullet here: the complement's one rule.
const RULE: &str = " should cite FS.";

/// The `### Citation directions` section of a version-2 config: an `FS` folder
/// outside every place below, one case's own tables, and `should = ["FS"]` for
/// the complement.
fn section(name: &str, tables: &str) -> String {
    let root = test_root(name);
    write(
        &root.join("grund.toml"),
        &format!(
            "grund_config_version = 2\nproject_name = \"t\"\n\
             [schema.kinds.FS]\nfolders = [\"spec\"]\n{tables}\
             [rules.citations.code]\nshould = [\"FS\"]\n"
        ),
    );
    let config = load_config(&root).expect("load config");
    citation_directions_section(config.project(), config.run()).expect("the config declares rules")
}

/// The complement's bullet in `section`: the one bullet that carries its rule.
fn code_bullet(section: &str) -> String {
    let bullets: Vec<&str> = section
        .lines()
        .filter(|line| line.starts_with("- ") && line.ends_with(RULE))
        .collect();
    assert_eq!(bullets.len(), 1, "{section}");
    bullets[0].to_string()
}

/// §FS-init.2.3.5: folders are named as the Project map row labels them, in one
/// bold span, each with its trailing `/`.
#[test]
#[ignore = "red until #1502 names the complement's places in its bullet; implement removes this"]
fn complement_folders_are_named_in_the_subject() {
    let section = section(
        "complement_subject_folders",
        "[schema.kinds.code]\nfolders = [\"src\", \"tests\"]\n",
    );
    assert_eq!(
        code_bullet(&section),
        "- Each source file in **src/, tests/** that cites anything should cite FS."
    );
}

/// §FS-init.2.3.5: a file and a folder take the same form, the file bare, in
/// place order.
#[test]
#[ignore = "red until #1502 names the complement's places in its bullet; implement removes this"]
fn complement_files_and_folders_take_the_one_form() {
    let section = section(
        "complement_subject_mixed",
        "[schema.kinds.code]\nfiles = [\"build.gradle\"]\nfolders = [\"src\"]\n",
    );
    assert_eq!(
        code_bullet(&section),
        "- Each source file in **build.gradle, src/** that cites anything should cite FS."
    );
}

/// §FS-init.2.3.5: files alone keep *source file*: the non-citable row's file
/// forms would state a rule over Markdown files the code rule never judges
/// (§FS-check.3.11).
#[test]
#[ignore = "red until #1502 names the complement's places in its bullet; implement removes this"]
fn complement_files_alone_keep_source_file() {
    let section = section(
        "complement_subject_files",
        "[schema.kinds.code]\nfiles = [\"build.gradle\", \"settings.gradle\"]\n",
    );
    assert_eq!(
        code_bullet(&section),
        "- Each source file in **build.gradle, settings.gradle** that cites anything should cite FS."
    );
}

/// §FS-init.2.3.5: one file is no exception, never `The file **…**`.
#[test]
#[ignore = "red until #1502 names the complement's places in its bullet; implement removes this"]
fn a_single_complement_file_takes_the_one_form() {
    let section = section(
        "complement_subject_single_file",
        "[schema.kinds.code]\nfiles = [\"build.gradle\"]\n",
    );
    assert_eq!(
        code_bullet(&section),
        "- Each source file in **build.gradle** that cites anything should cite FS."
    );
}

/// §FS-init.2.3.5, §FS-config-v2.schema.places.ownership: a place that holds
/// another row's folder or file leaves that row's files out in the map row's
/// words; a place another row holds, holding none itself, adds nothing.
#[test]
#[ignore = "red until #1502 names the complement's places in its bullet; implement removes this"]
fn a_place_holding_another_rows_place_leaves_its_files_out() {
    let folder = section(
        "complement_subject_holds_folder",
        "[schema.kinds.AR]\nfolders = [\"docs/ar\"]\n\
         [schema.kinds.code]\nfolders = [\"docs\", \"src\"]\n",
    );
    assert_eq!(
        code_bullet(&folder),
        "- Each source file in **docs/, src/** that no other row claims and that cites anything \
         should cite FS."
    );
    let file = section(
        "complement_subject_holds_file",
        "[schema.kinds.GOAL]\nfiles = [\"docs/goals.md\"]\n\
         [schema.kinds.code]\nfolders = [\"docs\"]\n",
    );
    assert_eq!(
        code_bullet(&file),
        "- Each source file in **docs/** that no other row claims and that cites anything should \
         cite FS."
    );
    let held = section(
        "complement_subject_held",
        "[schema.kinds.code]\nfolders = [\"spec/generated\"]\n",
    );
    assert_eq!(
        code_bullet(&held),
        "- Each source file in **spec/generated/** that cites anything should cite FS."
    );
}

/// §FS-init.2.3.5: with places, the title stays in the map row and out of the
/// bullet, so a titled complement reads as an untitled one.
#[test]
#[ignore = "red until #1502 names the complement's places in its bullet; implement removes this"]
fn a_titled_complement_with_places_leaves_its_title_out() {
    let section = section(
        "complement_subject_titled_places",
        "[schema.kinds.code]\nfolders = [\"src\", \"tests\"]\n\
         [presentation.kinds.code]\ntitle = \"Sources and tests\"\n",
    );
    assert_eq!(
        code_bullet(&section),
        "- Each source file in **src/, tests/** that cites anything should cite FS."
    );
    assert!(!section.contains("Sources and tests"), "{section}");
}

/// §FS-init.2.3.5: with no places the complement's extent is the config root
/// and the map has no row for it, so the bullet keeps its name and its title
/// where it has one. A guard: true before #1502 and after it.
#[test]
fn a_complement_with_no_places_stays_outside_the_project_map() {
    for (name, tables, subject) in [
        (
            "complement_subject_no_row",
            "",
            "- Each source file outside the Project map (**code**) that cites anything",
        ),
        (
            "complement_subject_empty_row",
            "[schema.kinds.code]\n",
            "- Each source file outside the Project map (**code**) that cites anything",
        ),
        (
            "complement_subject_titled_no_places",
            "[schema.kinds.code]\n[presentation.kinds.code]\ntitle = \"Sources and tests\"\n",
            "- Each source file outside the Project map (**code**: Sources and tests) that cites \
             anything",
        ),
    ] {
        assert_eq!(
            code_bullet(&section(name, tables)),
            format!("{subject}{RULE}"),
            "{name}"
        );
    }
}
