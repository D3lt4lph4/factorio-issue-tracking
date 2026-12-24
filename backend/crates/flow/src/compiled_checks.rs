//! The configured checks with their patterns compiled once, and which of them a work item fails.

use regex::Regex;

use factory_domain::check::Check;
use factory_domain::work_item::WorkItem;

pub struct CompiledChecks {
    checks: Vec<(Check, Regex)>,
}

impl CompiledChecks {
    /// A check whose pattern does not compile is left out; the configuration validation rejects such patterns.
    pub fn new(checks: &[Check]) -> Self {
        Self {
            checks: checks
                .iter()
                .filter_map(|check| {
                    Regex::new(&check.pattern)
                        .ok()
                        .map(|regex| (check.clone(), regex))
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
            .filter(move |(check, _)| check.applies_to == "all" || check.applies_to == line_key)
            .filter(move |(_, regex)| {
                !regex.is_match(&work_item.title)
                    && !work_item
                        .description
                        .as_deref()
                        .is_some_and(|description| regex.is_match(description))
            })
            .map(|(check, _)| check.name.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::{check, work_item};

    fn failed(checks: &CompiledChecks, line_key: &str, work_item: &WorkItem) -> Vec<String> {
        checks
            .failed_by(line_key, work_item)
            .map(str::to_string)
            .collect()
    }

    #[test]
    fn match_in_title_or_description_passes() {
        let checks = CompiledChecks::new(&[check("Task", "all", r"TASK-\d+")]);
        let mut work_item = work_item(1, &[]);
        work_item.title = "Fix TASK-12".to_string();
        assert!(failed(&checks, "dev", &work_item).is_empty());
        work_item.title = "Fix".to_string();
        work_item.description = Some("See TASK-12".to_string());
        assert!(failed(&checks, "dev", &work_item).is_empty());
    }

    #[test]
    fn no_match_fails() {
        let checks = CompiledChecks::new(&[check("Task", "all", r"TASK-\d+")]);
        let work_item = work_item(1, &[]);
        assert_eq!(failed(&checks, "dev", &work_item), vec!["Task"]);
    }

    #[test]
    fn check_applying_to_one_line_only() {
        let checks = CompiledChecks::new(&[check("Ticket", "bugs", r"ZD-\d+")]);
        let work_item = work_item(1, &[]);
        assert_eq!(failed(&checks, "bugs", &work_item), vec!["Ticket"]);
        assert!(failed(&checks, "dev", &work_item).is_empty());
    }

    #[test]
    fn invalid_pattern_is_left_out() {
        let checks = CompiledChecks::new(&[check("Broken", "all", "(")]);
        assert!(failed(&checks, "dev", &work_item(1, &[])).is_empty());
    }
}
