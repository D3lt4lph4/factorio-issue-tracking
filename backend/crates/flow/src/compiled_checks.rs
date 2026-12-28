//! The configured checks with their patterns compiled once, and which of them a work item fails.

use regex::Regex;

use factory_domain::aggregates::floor_configuration::check::{ALL_LINES, Check};
use factory_domain::aggregates::synced_work_item::work_item::WorkItem;

pub struct CompiledChecks {
    checks: Vec<(Check, Regex)>,
}

impl CompiledChecks {
    /// A check whose pattern does not compile is left out; the configuration validation rejects such patterns.
    pub fn new(checks: &[Check]) -> Self {
        Self {
            checks: checks
                .iter()
                .filter_map(|check: &Check| {
                    Regex::new(&check.pattern)
                        .ok()
                        .map(|regex: Regex| (check.clone(), regex))
                })
                .collect(),
        }
    }

    /// The names of the checks that apply to the line (`all` or its key) and match neither the title nor the description.
    pub fn failed_by<'a>(
        &'a self,
        line_key: &'a str,
        work_item: &'a WorkItem,
    ) -> impl Iterator<Item = &'a str> + 'a {
        self.checks
            .iter()
            .filter(move |(check, _): &&(Check, Regex)| {
                check.applies_to == ALL_LINES || check.applies_to == line_key
            })
            .filter(move |(_, regex): &&(Check, Regex)| {
                !regex.is_match(&work_item.title)
                    && !work_item
                        .description
                        .as_deref()
                        .is_some_and(|description: &str| regex.is_match(description))
            })
            .map(|(check, _): &(Check, Regex)| check.name.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::*;

    /// The key of a line, for a check that applies to every line.
    const ANY_LINE_KEY: &str = "dev";

    fn failed_check_names(checks: &[Check], line_key: &str, work_item: &WorkItem) -> Vec<String> {
        CompiledChecks::new(checks)
            .failed_by(line_key, work_item)
            .map(str::to_string)
            .collect()
    }

    /// Asks every work item for a task identifier.
    fn task_check() -> Check {
        check("Task").matching(r"TASK-\d+")
    }

    #[test]
    fn a_work_item_whose_title_matches_a_check_passes_it() {
        let work_item: WorkItem = WorkItem {
            title: "Fix TASK-12".to_string(),
            ..any_work_item()
        };
        assert!(failed_check_names(&[task_check()], ANY_LINE_KEY, &work_item).is_empty());
    }

    #[test]
    fn a_work_item_whose_description_alone_matches_a_check_passes_it() {
        let work_item: WorkItem = WorkItem {
            title: "Fix".to_string(),
            description: Some("See TASK-12".to_string()),
            ..any_work_item()
        };
        assert!(failed_check_names(&[task_check()], ANY_LINE_KEY, &work_item).is_empty());
    }

    #[test]
    fn a_work_item_that_matches_a_check_nowhere_fails_it() {
        let work_item: WorkItem = WorkItem {
            title: "Fix".to_string(),
            description: None,
            ..any_work_item()
        };
        assert_eq!(
            failed_check_names(&[task_check()], ANY_LINE_KEY, &work_item),
            vec!["Task"]
        );
    }

    #[test]
    fn a_check_applying_to_one_line_is_not_asked_of_the_others() {
        let checks: [Check; 1] = [check("Ticket").matching(r"ZD-\d+").applying_to_line("bugs")];
        let work_item_without_ticket: WorkItem = any_work_item();
        assert_eq!(
            failed_check_names(&checks, "bugs", &work_item_without_ticket),
            vec!["Ticket"]
        );
        assert!(failed_check_names(&checks, "dev", &work_item_without_ticket).is_empty());
    }

    #[test]
    fn a_check_whose_pattern_does_not_compile_is_left_out() {
        let checks: [Check; 1] = [check("Broken").matching("(")];
        assert!(failed_check_names(&checks, ANY_LINE_KEY, &any_work_item()).is_empty());
    }
}
