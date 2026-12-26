//! Compares a text with the one recorded in a committed file, so that a change of behaviour is seen.

use std::path::Path;

/// Set to `1` to write the recorded files again instead of comparing with them.
const REWRITE_VARIABLE_NAME: &str = "RECORD_SNAPSHOT";

/// Fails at the first line of `current_text` that differs from the recorded file. Writes the file instead when it is
/// absent or when `RECORD_SNAPSHOT=1`.
pub fn assert_matches_recorded_file(recorded_file: &Path, current_text: &str) {
    let rewrite_requested: bool = std::env::var(REWRITE_VARIABLE_NAME)
        .is_ok_and(|variable_text: String| variable_text == "1");
    if rewrite_requested || !recorded_file.exists() {
        std::fs::write(recorded_file, current_text).unwrap_or_else(|error: std::io::Error| {
            panic!("cannot write {}: {error}", recorded_file.display())
        });
        return;
    }
    let recorded_text: String =
        std::fs::read_to_string(recorded_file).unwrap_or_else(|error: std::io::Error| {
            panic!("cannot read {}: {error}", recorded_file.display())
        });
    if recorded_text != current_text {
        panic!(
            "the behaviour differs from {}\n{}\nIf the change is meant, run the test again with {REWRITE_VARIABLE_NAME}=1 and review the diff of the file.",
            recorded_file.display(),
            first_difference(&recorded_text, current_text)
        );
    }
}

/// The first line that differs, with the few lines before it that tell where it is.
fn first_difference(recorded_text: &str, current_text: &str) -> String {
    const LINE_COUNT_SHOWN_BEFORE: usize = 8;

    let recorded_lines: Vec<&str> = recorded_text.lines().collect();
    let current_lines: Vec<&str> = current_text.lines().collect();
    let longest_line_count: usize = recorded_lines.len().max(current_lines.len());
    let Some(differing_line_index): Option<usize> =
        (0..longest_line_count).find(|&line_index: &usize| {
            recorded_lines.get(line_index) != current_lines.get(line_index)
        })
    else {
        return "only the line endings differ".to_string();
    };
    let lines_before: &[&str] = &recorded_lines
        [differing_line_index.saturating_sub(LINE_COUNT_SHOWN_BEFORE)..differing_line_index];
    format!(
        "first difference at line {}:\n{}\n- recorded: {}\n- now:      {}",
        differing_line_index + 1,
        lines_before.join("\n"),
        recorded_lines
            .get(differing_line_index)
            .unwrap_or(&"(end of the text)"),
        current_lines
            .get(differing_line_index)
            .unwrap_or(&"(end of the text)"),
    )
}
