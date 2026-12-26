/// How task identifiers look in titles, learned from a check pattern such as `TASK-\d+`: literal letters, then digits.
#[derive(Debug, Clone, PartialEq)]
pub struct TaskIdentifierShape {
    literal_prefix: String,
}

impl TaskIdentifierShape {
    /// `None` when the pattern is not a literal prefix followed by `\d+`.
    pub fn from_pattern(pattern: &str) -> Option<Self> {
        let literal_prefix: &str = pattern.strip_suffix("\\d+")?;
        let is_literal: bool = !literal_prefix.is_empty()
            && literal_prefix.chars().all(|character: char| {
                character.is_ascii_alphanumeric() || character == '-' || character == '_'
            });
        is_literal.then(|| Self {
            literal_prefix: literal_prefix.to_string(),
        })
    }

    pub fn identifier(&self, task_number: u32) -> String {
        format!("{}{task_number}", self.literal_prefix)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_literal_prefix_followed_by_digits_is_understood() {
        let task_identifier_shape: TaskIdentifierShape =
            TaskIdentifierShape::from_pattern("TASK-\\d+").unwrap();
        let task_number: u32 = 42;
        assert_eq!(task_identifier_shape.identifier(task_number), "TASK-42");
    }

    #[test]
    fn a_pattern_with_alternatives_is_not_understood() {
        assert_eq!(TaskIdentifierShape::from_pattern("(A|B)-\\d+"), None);
    }

    #[test]
    fn digits_without_a_prefix_are_not_understood() {
        assert_eq!(TaskIdentifierShape::from_pattern("\\d+"), None);
    }

    #[test]
    fn a_fixed_count_of_digits_is_not_understood() {
        assert_eq!(TaskIdentifierShape::from_pattern("TASK-\\d{3}"), None);
    }

    #[test]
    fn a_pattern_without_digits_is_not_understood() {
        assert_eq!(TaskIdentifierShape::from_pattern("TASK-"), None);
    }
}
