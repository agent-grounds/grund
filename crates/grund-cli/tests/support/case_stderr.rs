// The stderr-conciseness half of case_runner.rs judges ordinary diagnostics,
// JSON shapes and unwrapped migration entries (§FS-config-migrate.2.2).
// It shares case_name and the manifest readers with the runner.

#[path = "case_query_note.rs"]
mod query_note;

/// Whether a case's command selects `--format json`. Decided from the
/// expanded argument vector rather than the raw `command.args` text, because
/// the corpus spells the flag both ways: `--format=json` in one argument, or
/// `--format` and `json` as two.
fn command_selects_json(args: &[String]) -> bool {
    args.iter().any(|arg| arg == "--format=json")
        || args
            .windows(2)
            .any(|pair| pair[0] == "--format" && pair[1] == "json")
}

/// A non-zero case's `expected.stderr` must stay a concise diagnostic
/// (`tests/e2e/README.md`, "Error output is part of the contract"). Reads the
/// case's `expected.exit` — a clean case has nothing to judge — then hands the
/// judgement itself to [`assert_stderr_is_concise`], which touches no file and
/// is what the self-tests at the bottom of this file drive directly.
fn assert_expected_errors_are_concise(
    case: &Path,
    name: &str,
    execution: &CaseExecution,
    stderr: &str,
) {
    if read_to_string(case.join("expected.exit")).trim() == "0" {
        return;
    }
    assert_stderr_is_concise(
        name,
        command_selects_json(&execution.args),
        command_is_config_migrate(&execution.args, execution.is_external),
        stderr,
    );
}

/// §FS-config-migrate.2.2: only Grund's migration report owns these records.
/// Match the dispatched command, never tokens in an external or unrelated argv.
/// `config` removes `--path-base` before dispatching its action (§FS-cli.3.4).
fn command_is_config_migrate(args: &[String], is_external: bool) -> bool {
    if is_external || args.first().map(String::as_str) != Some("config") {
        return false;
    }
    let mut words = args[1..].iter().map(String::as_str);
    while let Some(word) = words.next() {
        match word {
            "--path-base" => {
                if !matches!(words.next(), Some("project" | "invocation")) {
                    return false;
                }
            }
            "--path-base=project" | "--path-base=invocation" => {}
            action => return action == "migrate",
        }
    }
    false
}

/// §FS-config-migrate.2.2: eligibility starts at this exact block heading and
/// ends at the first line that is not a well-formed listed-comment record.
const MIGRATION_COMMENT_HEADING: &str =
    "comments with no single key to follow (--write refuses; --drop-comments drops exactly these):";

fn is_migration_comment_record(line: &str) -> bool {
    let Some((location, entry)) = line.strip_prefix("  ").and_then(|s| s.split_once("  ")) else {
        return false;
    };
    let Some((path, range)) = location.rsplit_once(':') else {
        return false;
    };
    let positive_line = |s: &str| {
        (!s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
            .then(|| s.parse::<usize>().ok())
            .flatten()
            .filter(|n| *n > 0)
    };
    let valid_range = if let Some((first, last)) = range.split_once('-') {
        matches!((positive_line(first), positive_line(last)), (Some(a), Some(b)) if a <= b)
    } else {
        positive_line(range).is_some()
    };
    let Some((attachment, guidance)) = entry.split_once(": ") else {
        return false;
    };
    let attached_key = attachment
        .strip_prefix("above ")
        .or_else(|| attachment.strip_prefix("inside "));
    !path.trim().is_empty()
        && path.trim() == path
        && valid_range
        && (attachment == "standing alone" || attached_key.is_some_and(is_migration_v1_key))
        && !guidance.trim().is_empty()
        && guidance.trim() == guidance
}

/// The v1 attachment spelling: a root key, a table, or a table and key.
fn is_migration_v1_key(key: &str) -> bool {
    let identifier = |s: &str| {
        !s.is_empty()
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    };
    if !key.starts_with('[') {
        return identifier(key);
    }
    let (header, key) = key
        .split_once(' ')
        .map_or((key, None), |(h, k)| (h, Some(k)));
    let table = header
        .strip_prefix("[[")
        .and_then(|s| s.strip_suffix("]]"))
        .or_else(|| header.strip_prefix('[').and_then(|s| s.strip_suffix(']')));
    table.is_some_and(|s| s.split('.').all(identifier)) && key.is_none_or(identifier)
}

/// The absorbed-scan config error opens with this, after its `members`-line
/// breadcrumb. It was a carried warning for three releases before it became an
/// error, and its sentence is the one §FS-check.3.30 fixes, so it keeps those
/// bytes rather than the cap.
const ABSORBED_SCAN_SENTENCE: &str = ": [workspace] members swallows this project's whole scan — ";

/// A pinned `[citations]` target the run cannot accept was a load warning until
/// `0.19.0` made it an error (§FS-config.3.9.5), so its line ends in this
/// clause and keeps the bytes that point fixes rather than the cap.
const PROMOTED_LOAD_WARNING_SUFFIX: &str = "; this became an error in grund 0.19.0";

/// The six version-2 load warnings of grund 0.23.0 became refusals in 1.0.0, each in its
/// warning's words (§DF-markdown-homes-refused-in-1-0.2.1), so it keeps the bytes the
/// carried warning had rather than the cap.
const PROMOTED_1_0_LOAD_WARNING_SUFFIX: &str = "; this became an error in grund 1.0.0";

/// A migration preview that only listed comments refuse prints its complete
/// report under `--full` and still exits `1` (§FS-config-migrate.1.3). Its
/// `written:` lines spell a whole default, never wrapped (§FS-config-migrate.2.2),
/// so they keep the bytes the candidate fixes rather than the cap.
const MIGRATE_DEFAULT_WRITTEN_SUFFIX: &str = ": version 1's default, written out";

/// The refusal of an empty string in `[scan] extensions` says what the entry reads, which runs it
/// past the cap (§FS-config-migrate.3.1.9), so it keeps the bytes that point fixes rather than the
/// cap. Every other entry's refusal stops before this clause and keeps the cap.
const MIGRATE_EMPTY_EXTENSION_SUFFIX: &str =
    "; version 1 reads every file with no extension through it, and version 2 reads none";

/// The `[scan] exclude` refusal says its second repair is for a directory, which runs it past the
/// cap (§FS-config.3.5.16), so it keeps the bytes that point fixes rather than the cap.
const SCAN_EXCLUDE_DIRECTORY_REPAIR_SUFFIX: &str =
    "to exclude every directory of that name at any depth";

/// The repair of a value row says what removal costs and names the rewrite, which runs it past
/// the cap (§FS-config-migrate.3.1.7), so it keeps the bytes that point fixes rather than the
/// cap. A repair that opens otherwise keeps the cap.
const MIGRATE_VALUE_KEY_REPAIR_PREFIX: &str = "  repair: removing value";

/// A value source's *Fix* says how to keep it out of the scan and why `exclude` will not, which
/// runs a long reason past the cap (§FS-check.2.4.3), so it keeps the bytes that point fixes.
const SCAN_VALUE_SOURCE_REPAIR_SUFFIX: &str =
    "by moving it out of the value home, because exclude does not reach a value source";

/// The same for a path the command was given, whose *Fix* says why `exclude` will not reach it.
const SCAN_PASSED_PATH_REPAIR_SUFFIX: &str =
    "by not passing it, because exclude does not prune a path the command is given";

/// A fetch into a home the scan does not read names `check`'s whole unread reason and the way
/// through (§FS-fetch.4.2.1), so the line keeps the bytes that point fixes rather than the cap.
const FETCH_UNREAD_HOME_SUFFIX: &str = ", or remove its `fetch`";
const FETCH_UNREAD_HOME_CLAUSE: &str = ", so the scan would not read what fetch writes; give the file";
/// The same for a folder home's `<ID>.md` the walk skips, whose reason and repair both name the
/// rule (§FS-fetch.4.2.1).
const FETCH_EXCLUDED_HOME_CLAUSE: &str = ", so the scan would not read what fetch writes; ";
const FETCH_EXCLUDED_HOME_SUFFIX: &str = ", and fetch again";

/// A fetch that would delete a hand-written declaration names the file, the line and both IDs
/// twice over (§FS-fetch.3.1), so the line keeps the bytes that point fixes rather than the cap.
const FETCH_NESTED_DELETE_CLAUSE: &str = " would delete it; move ";

/// Admission relays `check`'s own finding, warnings included, at the output's line
/// (§FS-fetch.admission.3), so the line is held to what holds `check`'s, not to the cap.
const FETCH_OUTPUT_LINE_PREFIX: &str = "error: fetch output line ";

fn is_relayed_check_finding(line: &str) -> bool {
    line.strip_prefix(FETCH_OUTPUT_LINE_PREFIX).is_some_and(|rest| {
        let digits = rest.find(|ch: char| !ch.is_ascii_digit()).unwrap_or(0);
        digits > 0 && rest[digits..].starts_with(": ")
    })
}

/// The judgement, isolated from the filesystem. A `--format json` case's
/// stderr is not uniformly JSON (§FS-errors.5.2.2): a launch-time `error: …`
/// line stays text and keeps the plain 180-byte cap, while a carried text
/// warning keeps the bytes its own specification already fixes
/// (§FS-check.4.10), and so does the absorbed-scan error (§FS-check.3.30). Only a line that opens a JSON object is parsed and
/// judged by its `message` field instead of its serialized length — the
/// scaffolding around it (§FS-distribution.3.0.1's `severity`, `path`,
/// `line`, `code`, `sites`, `authority`) is fixed cost the conciseness policy
/// was never about. Within Grund's exact migration comment-list block, only
/// well-formed entries keep their unwrapped guidance (§FS-config-migrate.2.2).
/// All other lines retain their limits; aggregate summaries remain forbidden.
fn assert_stderr_is_concise(name: &str, json_case: bool, migration_case: bool, stderr: &str) {
    assert!(
        !stderr.contains("error(s)") && !stderr.contains("warning(s)"),
        "{name}: stderr should not include aggregate summaries"
    );
    let mut in_comment_list = false;
    for line in stderr.lines() {
        let comment_record = migration_case && in_comment_list && is_migration_comment_record(line);
        in_comment_list = migration_case && (line == MIGRATION_COMMENT_HEADING || comment_record);
        if line.trim().is_empty() || comment_record {
            continue;
        }
        if line.starts_with("warning: ")
            || (line.starts_with("error: ") && line.contains(ABSORBED_SCAN_SENTENCE))
            || (line.starts_with("error: ") && line.ends_with(PROMOTED_LOAD_WARNING_SUFFIX))
            || (line.starts_with("error: ") && line.ends_with(PROMOTED_1_0_LOAD_WARNING_SUFFIX))
            || (line.starts_with("error: ")
                && line.ends_with(SCAN_EXCLUDE_DIRECTORY_REPAIR_SUFFIX))
            || (line.starts_with("error: ") && line.ends_with(SCAN_VALUE_SOURCE_REPAIR_SUFFIX))
            || (line.starts_with("error: ") && line.ends_with(SCAN_PASSED_PATH_REPAIR_SUFFIX))
            || (line.starts_with("error: ")
                && line.contains(FETCH_UNREAD_HOME_CLAUSE)
                && line.ends_with(FETCH_UNREAD_HOME_SUFFIX))
            || (line.starts_with("error: kind `")
                && line.contains(FETCH_EXCLUDED_HOME_CLAUSE)
                && line.ends_with(FETCH_EXCLUDED_HOME_SUFFIX))
            || (line.starts_with("error: cannot fetch ")
                && line.contains(FETCH_NESTED_DELETE_CLAUSE))
            || is_relayed_check_finding(line)
            || (line.starts_with("written: ") && line.ends_with(MIGRATE_DEFAULT_WRITTEN_SUFFIX))
            || (line.starts_with("refused: ") && line.ends_with(MIGRATE_EMPTY_EXTENSION_SUFFIX))
            || (migration_case && line.starts_with(MIGRATE_VALUE_KEY_REPAIR_PREFIX))
        {
            continue;
        } else if json_case && line.starts_with('{') {
            assert_json_diagnostic_is_concise(name, line);
        } else {
            assert!(
                query_note::prose_len(line).unwrap_or(line.len()) <= 180,
                "{name}: stderr line is too long for a concise diagnostic: {line}"
            );
        }
    }
}

/// Parse one `{`-line as the diagnostic object §FS-errors.5.2 / §FS-distribution.3.0.1
/// promise, assert its shape, and cap its `message`. Every rejection names the
/// case and the whole line, exactly as the plain-text cap does.
fn assert_json_diagnostic_is_concise(name: &str, line: &str) {
    let value: serde_json::Value = serde_json::from_str(line)
        .unwrap_or_else(|err| panic!("{name}: stderr line is not valid JSON ({err}): {line}"));
    let object = value
        .as_object()
        .unwrap_or_else(|| panic!("{name}: stderr JSON line is not an object: {line}"));

    let mut actual_keys: Vec<&str> = object.keys().map(String::as_str).collect();
    actual_keys.sort_unstable();
    // §FS-errors.5.2: `authority` is present on every record of this shape and
    // always null here, so the key set is one set rather than a conditional.
    let mut expected_keys = [
        "severity",
        "path",
        "line",
        "code",
        "message",
        "sites",
        "authority",
    ];
    expected_keys.sort_unstable();
    assert_eq!(
        actual_keys, expected_keys,
        "{name}: stderr JSON line has the wrong key set: {line}"
    );

    let severity = object.get("severity").and_then(|v| v.as_str());
    assert!(
        matches!(severity, Some("error") | Some("warning")),
        "{name}: stderr JSON `severity` must be \"error\" or \"warning\": {line}"
    );
    assert!(
        object
            .get("code")
            .and_then(|v| v.as_str())
            .is_some_and(|code| !code.is_empty()),
        "{name}: stderr JSON `code` must be a non-empty string: {line}"
    );
    let message = object
        .get("message")
        .and_then(|v| v.as_str())
        .filter(|message| !message.is_empty())
        .unwrap_or_else(|| {
            panic!("{name}: stderr JSON `message` must be a non-empty string: {line}")
        });
    assert!(
        // §FS-check.checks.closed-citation-grounding fixes a full settings-and-remedies
        // sentence; as in text above, that config warning exceeds the ordinary cap.
        message.len() <= 180 || object.get("code").and_then(|v| v.as_str()) == Some("closed-citation-grounding"),
        "{name}: stderr JSON `message` is too long for a concise diagnostic ({} bytes): {line}",
        message.len()
    );
    assert!(
        matches!(
            object.get("path"),
            Some(serde_json::Value::Null) | Some(serde_json::Value::String(_))
        ),
        "{name}: stderr JSON `path` must be null or a string: {line}"
    );
    assert!(
        matches!(object.get("line"), Some(v) if v.is_null() || v.is_number()),
        "{name}: stderr JSON `line` must be null or a number: {line}"
    );
    assert_json_sites_are_well_formed(name, line, object.get("sites"));
    assert_json_authority_is_well_formed(name, line, object.get("authority"));
}

/// §FS-errors.5.2: `authority` names the rules that authored a finding, and no
/// query failure or run-level line is a rule's — so on stderr it is `null`, and
/// the shape it takes elsewhere (a list of origin strings) is asserted here too,
/// so one renderer cannot start emitting a shape the other never would.
fn assert_json_authority_is_well_formed(
    name: &str,
    line: &str,
    authority: Option<&serde_json::Value>,
) {
    match authority {
        Some(serde_json::Value::Null) => {}
        Some(serde_json::Value::Array(entries)) => {
            for origin in entries {
                assert!(
                    matches!(origin, serde_json::Value::String(origin) if !origin.is_empty()),
                    "{name}: stderr JSON `authority` entry must be a non-empty string: {line}"
                );
            }
        }
        _ => panic!("{name}: stderr JSON `authority` must be null or an array: {line}"),
    }
}

/// `sites` is `null`, or a list of `{ path, line }` locating every site of a
/// multi-site finding (§FS-distribution.3.0.1) — unlike the diagnostic's own
/// `path` / `line`, a site always has both: it exists to say where.
fn assert_json_sites_are_well_formed(name: &str, line: &str, sites: Option<&serde_json::Value>) {
    match sites {
        Some(serde_json::Value::Null) => {}
        Some(serde_json::Value::Array(entries)) => {
            for site in entries {
                let site = site.as_object().unwrap_or_else(|| {
                    panic!("{name}: stderr JSON `sites` entry is not an object: {line}")
                });
                let mut keys: Vec<&str> = site.keys().map(String::as_str).collect();
                keys.sort_unstable();
                assert_eq!(
                    keys,
                    ["line", "path"],
                    "{name}: stderr JSON `sites` entry has the wrong key set: {line}"
                );
                assert!(
                    matches!(site.get("path"), Some(serde_json::Value::String(_))),
                    "{name}: stderr JSON `sites[].path` must be a string: {line}"
                );
                assert!(
                    matches!(site.get("line"), Some(v) if v.is_number()),
                    "{name}: stderr JSON `sites[].line` must be a number: {line}"
                );
            }
        }
        _ => panic!("{name}: stderr JSON `sites` must be null or an array: {line}"),
    }
}

#[cfg(test)]
mod stderr_concise_tests {
    use super::assert_stderr_is_concise;
    use std::panic::{self, AssertUnwindSafe};

    /// Runs the judgement and returns the panic message, or panics itself if
    /// the stderr under test was wrongly accepted.
    fn rejects(json_case: bool, stderr: &str) -> String {
        match panic::catch_unwind(AssertUnwindSafe(|| {
            assert_stderr_is_concise("case", json_case, false, stderr)
        })) {
            Ok(()) => panic!("expected stderr to be rejected, but it passed: {stderr}"),
            Err(payload) => payload
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| payload.downcast_ref::<&str>().map(|s| (*s).to_string()))
                .unwrap_or_default(),
        }
    }

    #[test]
    fn json_case_accepts_a_representative_diagnostic_object() {
        let message = "ambiguous section: FS-001-login.1 (declared at \
                        docs/functional-spec/FS-001-login.md:5, \
                        docs/functional-spec/FS-001-login.md:9)";
        assert!(message.len() <= 180, "fixture message grew past the cap");
        let line = format!(
            "{{\"severity\":\"error\",\"path\":null,\"line\":null,\
              \"code\":\"ambiguous-section\",\"message\":\"{message}\",\"sites\":null,\
              \"authority\":null}}"
        );
        assert!(line.len() > 180, "fixture line no longer exceeds the cap");
        assert_stderr_is_concise("case", true, false, &line);
    }

    #[test]
    fn json_case_rejects_a_message_over_the_cap() {
        let message = "x".repeat(181);
        let line = format!(
            "{{\"severity\":\"error\",\"path\":null,\"line\":null,\
              \"code\":\"c\",\"message\":\"{message}\",\"sites\":null,\"authority\":null}}"
        );
        let panic_message = rejects(true, &line);
        assert!(panic_message.contains("message"), "{panic_message}");
    }

    #[test]
    fn json_case_rejects_a_line_with_an_extra_key() {
        let line = "{\"severity\":\"error\",\"path\":null,\"line\":null,\"code\":\"c\",\
                     \"message\":\"m\",\"sites\":null,\"authority\":null,\"extra\":1}";
        let panic_message = rejects(true, line);
        assert!(panic_message.contains("key set"), "{panic_message}");
    }

    #[test]
    fn json_case_rejects_a_line_with_a_missing_key() {
        let line = "{\"severity\":\"error\",\"path\":null,\"code\":\"c\",\
                     \"message\":\"m\",\"sites\":null,\"authority\":null}";
        let panic_message = rejects(true, line);
        assert!(panic_message.contains("key set"), "{panic_message}");
    }

    #[test]
    fn json_case_rejects_malformed_json() {
        let panic_message = rejects(true, "{\"severity\":\"error\"");
        assert!(panic_message.contains("not valid JSON"), "{panic_message}");
    }

    #[test]
    fn json_case_still_caps_a_text_line() {
        let line = format!("error: {}", "x".repeat(180));
        assert!(line.len() > 180, "fixture line no longer exceeds the cap");
        let panic_message = rejects(true, &line);
        assert!(panic_message.contains("too long"), "{panic_message}");
    }

    #[test]
    fn nonzero_case_preserves_a_carried_text_warning() {
        let warning = format!("warning: {}", "x".repeat(220));
        let stderr = format!("{warning}\nerror: concise refusal\n");
        assert_stderr_is_concise("case", false, false, &stderr);
        assert_stderr_is_concise("case", true, false, &stderr);
    }

    #[test]
    fn nonzero_case_preserves_the_absorbed_scan_error_and_nothing_beside_it() {
        let error = format!(
            "error: grund.toml:16: [workspace] members swallows this project's whole scan — {}",
            "x".repeat(220)
        );
        assert_stderr_is_concise("case", false, false, &error);
        assert_stderr_is_concise("case", true, false, &error);
        let other = format!(
            "error: grund.toml:16: [workspace] members {}",
            "x".repeat(220)
        );
        let panic_message = rejects(false, &other);
        assert!(panic_message.contains("too long"), "{panic_message}");
    }

    #[test]
    fn nonzero_case_preserves_a_load_warning_promoted_in_1_0_0() {
        let error = format!(
            "error: grund.toml:8: [schema.sources.extensions] maps `md` to `rust`: {}; this \
             became an error in grund 1.0.0",
            "x".repeat(180)
        );
        assert_stderr_is_concise("case", false, false, &error);
    }

    #[test]
    fn nonzero_case_preserves_a_promoted_load_warning_and_nothing_beside_it() {
        let error = format!(
            "error: grund.toml: [citations.API] should names `web/WEB`: {} — check from \
             the workspace root; this became an error in grund 0.19.0",
            "x".repeat(180)
        );
        assert_stderr_is_concise("case", false, false, &error);
        let other = format!(
            "error: grund.toml: [citations.API] should names {}",
            "x".repeat(180)
        );
        let panic_message = rejects(false, &other);
        assert!(panic_message.contains("too long"), "{panic_message}");
    }

    #[test]
    fn nonzero_case_preserves_the_empty_extension_refusal_and_nothing_beside_it() {
        let refused = "refused: grund.toml:4: [scan] extensions names ``, which is not a final \
                       extension version 2 can map; version 1 reads every file with no extension \
                       through it, and version 2 reads none";
        assert!(refused.len() > 180, "fixture line no longer exceeds the cap");
        assert_stderr_is_concise("case", false, false, refused);
        let other = format!("refused: grund.toml:4: {}", "x".repeat(180));
        let panic_message = rejects(false, &other);
        assert!(panic_message.contains("too long"), "{panic_message}");
    }

    #[test]
    fn migration_case_preserves_the_value_key_repair_and_nothing_beside_it() {
        let repair = format!("  repair: removing value_chapter alone {}", "x".repeat(180));
        assert_stderr_is_concise("case", false, true, &repair);
        let panic_message = rejects(false, &repair);
        assert!(panic_message.contains("too long"), "{panic_message}");
    }

    #[test]
    fn text_case_rejects_a_line_over_the_cap() {
        let line = "x".repeat(223);
        let panic_message = rejects(false, &line);
        assert!(panic_message.contains("too long"), "{panic_message}");
    }
}

#[cfg(test)]
#[path = "case_migrate_stderr_tests.rs"]
mod stderr_migration_tests;
