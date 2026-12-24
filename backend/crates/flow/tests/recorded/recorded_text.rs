//! Compares a text with the one recorded in a committed file, so that a change of behaviour is seen.

use std::path::Path;

/// Set to `1` to write the recorded files again instead of comparing with them.
const RECORD_VARIABLE: &str = "RECORD_SNAPSHOT";

/// Fails at the first line of `current_text` that differs from the recorded file. Writes the file instead when it is
/// absent or when `RECORD_SNAPSHOT=1`.
pub fn assert_matches_recorded_file(recorded_file: &Path, current_text: &str) {
    let asked_to_record = std::env::var(RECORD_VARIABLE).is_ok_and(|value| value == "1");
    if asked_to_record || !recorded_file.exists() {
        std::fs::write(recorded_file, current_text)
            .unwrap_or_else(|error| panic!("cannot write {}: {error}", recorded_file.display()));
        return;
    }
    let recorded_text = std::fs::read_to_string(recorded_file)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", recorded_file.display()));
    if recorded_text != current_text {
        panic!(
            "the behaviour differs from {}\n{}\nIf the change is meant, run the test again with {RECORD_VARIABLE}=1 and review the diff of the file.",
            recorded_file.display(),
            first_difference(&recorded_text, current_text)
        );
    }
}

/// The first line that differs, with the few lines before it that tell where it is.
fn first_difference(recorded_text: &str, current_text: &str) -> String {
    const LINES_SHOWN_BEFORE: usize = 8;

    let recorded_lines: Vec<&str> = recorded_text.lines().collect();
    let current_lines: Vec<&str> = current_text.lines().collect();
    let longest_line_count = recorded_lines.len().max(current_lines.len());
    let Some(differing_index) = (0..longest_line_count)
        .find(|&line_index| recorded_lines.get(line_index) != current_lines.get(line_index))
    else {
        return "only the line endings differ".to_string();
    };
    let lines_before =
        &recorded_lines[differing_index.saturating_sub(LINES_SHOWN_BEFORE)..differing_index];
    format!(
        "first difference at line {}:\n{}\n- recorded: {}\n- now:      {}",
        differing_index + 1,
        lines_before.join("\n"),
        recorded_lines
            .get(differing_index)
            .unwrap_or(&"(end of the text)"),
        current_lines
            .get(differing_index)
            .unwrap_or(&"(end of the text)"),
    )
}
