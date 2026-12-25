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
    use crate::test_line::{LineBuilder, line};

    #[test]
    fn lines_of_distinct_categories_or_of_none_are_accepted() {
        let lines = [
            line("spec").in_category("cat::func"),
            line("split"),
            line("ops"),
            line("dev").in_category("cat::dev"),
        ];
        assert!(validate_categories(&lines).is_ok());
    }

    #[test]
    fn the_same_category_on_two_lines_is_rejected_naming_both() {
        let lines = [
            line("spec").in_category("cat::dev"),
            line("dev").in_category("cat::dev"),
        ];
        let error_message = validate_categories(&lines).unwrap_err().to_string();
        assert!(error_message.contains("`cat::dev`"));
        assert!(error_message.contains("`spec`") && error_message.contains("`dev`"));
    }
}
