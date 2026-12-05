//! How a `### Citation directions` section spells what it renders from the
//! config's form rather than from its rules (§FS-config-migrate.5.3): the config
//! grammar a grounding setting is named in, and the complement's subject
//! (§FS-init.2.3.5). The renderer in `citation_directions.rs` reads both from
//! here, so `init`, `check` and `config migrate`'s comparison word them once.

use crate::config::Project;

/// How a `### Citation directions` section spells the two things it renders from
/// the config's form rather than from its rules (§FS-config-migrate.5.3): the
/// config grammar a grounding setting is named in, and the complement's subject.
/// `init` and `check` spell both from the config they render
/// ([`DirectionsSpelling::of`]); `config migrate` spells both sides from its
/// candidate, so neither reads as a change of guidance.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct DirectionsSpelling {
    /// The config version a grounding setting is spelled in (§FS-init.2.3.5).
    pub(crate) grammar: u32,
    /// The complement bullet's subject, as [`complement_subject`] words it.
    pub(crate) complement: String,
}

impl DirectionsSpelling {
    /// The spelling `project`'s own `grund init` writes.
    pub(crate) fn of(project: &Project) -> Self {
        Self {
            grammar: project.version,
            complement: complement_subject(project),
        }
    }
}

/// The complement's subject (§FS-init.2.3.5). Wherever the Project map gives it
/// a row, which is exactly when it lists places (§FS-init.2.3.4,
/// §FS-config-v2.schema.places.complement), it names them by the labels that
/// row prints, [`Row::place_labels`](crate::config::Row::place_labels), in one
/// form whether they are folders, files or both, and without its title, which
/// the row prints. Where one of them holds a place of another row, that row owns
/// the files there (§FS-config-v2.schema.places.ownership), so the subject leaves
/// them out in the row's own words. With no places its extent is the config root and the
/// map gives it no row, so it keeps its name and says what it covers: its
/// `title` where the project wrote one. Every form says *source file*, because
/// the rule judges no Markdown file (§FS-check.3.11), and keeps the
/// load-bearing *that cites anything* (§FS-config.3.9.2).
fn complement_subject(project: &Project) -> String {
    let homeless = project.schema.complement_name();
    let row = project.schema.rows.iter().find(|row| row.name == homeless);
    if let Some(row) = row
        && let Some(places) = row.place_labels()
    {
        let unclaimed = if project.schema.holds_another_rows_place(row) {
            " that no other row claims and"
        } else {
            ""
        };
        return format!("Each source file in **{places}**{unclaimed} that cites anything");
    }
    let scope = project
        .kind_configs()
        .iter()
        .find(|configured| configured.kind == homeless)
        .and_then(|configured| configured.title.as_deref())
        .map_or_else(String::new, |title| format!(": {title}"));
    format!("Each source file outside the Project map (**{homeless}**{scope}) that cites anything")
}
