use std::collections::HashMap;

use factory_domain::label::Label;
use factory_domain::line::Line;

use crate::configuration_fault::ConfigurationFault;
use crate::configuration_place::ConfigurationPlace;
use crate::placed_fault::PlacedFault;
use crate::validated::{Validated, sound_unless};

/// A category label names one line, unless the lines sharing it are told apart: a later line may declare the category
/// of an earlier one that is only for some work items (it has an `only`).
pub fn validate_categories(lines: &[Line]) -> Validated<()> {
    let mut last_line_of_category: HashMap<&Label, &Line> = HashMap::new();
    let mut placed_faults: Vec<PlacedFault> = vec![];
    for line in lines {
        let Some(category): &Option<Label> = &line.category else {
            continue;
        };
        if let Some(earlier_line) = last_line_of_category.get(category)
            && earlier_line.only.is_none()
        {
            placed_faults.push(
                ConfigurationFault::DuplicateCategory {
                    category: category.clone(),
                    first_line_key: earlier_line.key.clone(),
                    second_line_key: line.key.clone(),
                }
                .at(ConfigurationPlace::line(&line.key).key("category")),
            );
        }
        last_line_of_category.insert(category, line);
    }
    sound_unless(placed_faults)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_line::{LineBuilder, line};
    use crate::test_refused_configuration::RefusedConfiguration;

    #[test]
    fn lines_of_distinct_categories_are_accepted() {
        let lines: [Line; 2] = [
            line("spec").in_category("cat::func"),
            line("dev").in_category("cat::dev"),
        ];
        assert!(validate_categories(&lines).is_ok());
    }

    #[test]
    fn several_lines_may_name_no_category() {
        assert!(validate_categories(&[line("split"), line("ops")]).is_ok());
    }

    #[test]
    fn the_same_category_on_two_lines_is_rejected_naming_both() {
        let lines: [Line; 2] = [
            line("spec").in_category("cat::dev"),
            line("dev").in_category("cat::dev"),
        ];
        let error_message: String = validate_categories(&lines).only_fault().to_string();
        assert!(error_message.contains("`cat::dev`"));
        assert!(error_message.contains("`spec`") && error_message.contains("`dev`"));
    }
}
