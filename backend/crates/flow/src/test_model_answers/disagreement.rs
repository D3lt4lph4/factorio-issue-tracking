use std::fmt;

/// How many are written out when there are many: they often have one cause.
const SHOWN_DISAGREEMENT_COUNT: usize = 3;

/// One case for which the code and the model give different answers.
pub struct Disagreement {
    pub question: &'static str,
    /// The configuration, and the work item when the question is about one.
    pub asked_about: String,
    pub model_answer: String,
    pub code_answer: String,
}

impl fmt::Display for Disagreement {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{}\n{}\n  model: {}\n  code:  {}",
            self.question, self.asked_about, self.model_answer, self.code_answer
        )
    }
}

/// Prints how many cases were compared (shown by `cargo test -- --nocapture`); fails when there was none, since the code
/// would then agree about nothing.
pub fn assert_no_disagreement(
    compared_cases: &str,
    compared_case_count: usize,
    disagreements: &[Disagreement],
) {
    println!("{compared_case_count} {compared_cases} compared with the model");
    assert!(compared_case_count > 0, "nothing was compared");
    let shown_disagreements: Vec<String> = disagreements
        .iter()
        .take(SHOWN_DISAGREEMENT_COUNT)
        .map(ToString::to_string)
        .collect();
    assert!(
        disagreements.is_empty(),
        "the code and the model disagree on {} of {compared_case_count} {compared_cases}; the first ones:\n\n{}\n",
        disagreements.len(),
        shown_disagreements.join("\n\n")
    );
}
