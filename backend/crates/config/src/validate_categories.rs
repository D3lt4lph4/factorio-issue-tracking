use std::collections::HashMap;

use factory_domain::line::Line;

use crate::error::ConfigError;

/// A category label names one line, unless the lines sharing it are told apart: a later line may declare the category
/// of an earlier one that is only for some work items (it has an `only`).
pub fn validate_categories(lines: &[Line]) -> Result<(), ConfigError> {
    let mut last_line_of_category: HashMap<&str, &Line> = HashMap::new();
    for line in lines {
        let Some(category) = line.category.as_deref() else {
            continue;
        };
        if let Some(earlier_line) = last_line_of_category.get(category)
            && earlier_line.only.is_none()
        {
            return Err(ConfigError::DuplicateCategory {
                category: category.to_string(),
                first_line_key: earlier_line.key.clone(),
                second_line_key: line.key.clone(),
            });
        }
        last_line_of_category.insert(category, line);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use factory_domain::line::LineDestination;

    fn line(key: &str, category: Option<&str>) -> Line {
        Line {
            key: key.to_string(),
            name: key.to_string(),
            steps: vec![],
            exits: vec![],
            storage: None,
            category: category.map(str::to_string),
            only: None,
            group: None,
            flows: factory_domain::line::ColumnFlow::Down,
            parked: vec![],
            ships_by: factory_domain::line::Shipping::Rocket,
            destination: LineDestination::EndsAt {
                state: "done".to_string(),
            },
        }
    }

    #[test]
    fn distinct_categories_and_lines_without_one_are_accepted() {
        let lines = [
            line("spec", Some("cat::func")),
            line("split", None),
            line("ops", None),
            line("dev", Some("cat::dev")),
        ];
        assert!(validate_categories(&lines).is_ok());
    }

    #[test]
    fn the_same_category_on_two_lines_is_rejected_naming_both() {
        let error = validate_categories(&[
            line("spec", Some("cat::dev")),
            line("dev", Some("cat::dev")),
        ])
        .unwrap_err();
        let message = error.to_string();
        assert!(message.contains("`cat::dev`"));
        assert!(message.contains("`spec`") && message.contains("`dev`"));
    }
}
