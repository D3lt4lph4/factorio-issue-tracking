use crate::label::Label;

use crate::computed::line_of_work_item::no_line_reason::NoLineReason;

/// The main label or the key of the line, or the reason why there is none.
pub type WorkItemAnswer = Result<String, NoLineReason>;

/// Reads `<answer> = <numbers of work items> ; <answer> = ...` into one answer per work item, in the order of the work
/// items. Panics unless each has exactly one.
pub fn parse_grouped_answers(grouped_answers: &str, work_item_count: usize) -> Vec<WorkItemAnswer> {
    let mut answer_of_each_work_item: Vec<Option<WorkItemAnswer>> = vec![None; work_item_count];
    for answer_group in grouped_answers.split(" ; ") {
        let (answer, work_item_numbers): (&str, &str) = answer_group
            .split_once(" = ")
            .expect("an answer is followed by the numbers of its work items");
        let work_item_answer: WorkItemAnswer = parse_answer(answer);
        for work_item_number in work_item_numbers.split(' ') {
            let work_item_number: usize = work_item_number
                .parse()
                .expect("a work item is told by its number");
            let earlier_answer: Option<WorkItemAnswer> =
                answer_of_each_work_item[work_item_number - 1].replace(work_item_answer.clone());
            assert!(
                earlier_answer.is_none(),
                "work item {work_item_number} has two answers: {grouped_answers}"
            );
        }
    }
    answer_of_each_work_item
        .into_iter()
        .map(|work_item_answer: Option<WorkItemAnswer>| {
            work_item_answer
                .unwrap_or_else(|| panic!("a work item has no answer: {grouped_answers}"))
        })
        .collect()
}

/// The reasons are named as they are served.
fn parse_answer(answer: &str) -> WorkItemAnswer {
    let words: Vec<&str> = answer.split(' ').collect();
    match words.as_slice() {
        ["ok", main_label_or_line_key] => Ok(main_label_or_line_key.to_string()),
        ["err", "no_main_label"] => Err(NoLineReason::NoMainLabel),
        ["err", "main_labels_without_priority", main_labels @ ..] => {
            Err(NoLineReason::MainLabelsWithoutPriority {
                main_labels: main_labels.iter().copied().map(Label::from).collect(),
            })
        }
        ["err", "not_taken_by_lines_of_main_label", main_label] => {
            Err(NoLineReason::NotTakenByLinesOfMainLabel {
                main_label: Label::from(*main_label),
            })
        }
        _ => panic!("not an answer about a work item: {answer}"),
    }
}

/// For the message of a failed test.
pub fn readable_answer(work_item_answer: &WorkItemAnswer) -> String {
    match work_item_answer {
        Ok(main_label_or_line_key) => main_label_or_line_key.clone(),
        Err(no_line_reason) => format!("none, because {no_line_reason:?}"),
    }
}
