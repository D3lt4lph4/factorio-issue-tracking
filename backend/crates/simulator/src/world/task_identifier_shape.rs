/// How task identifiers look in titles, learned from a check pattern such as `TASK-\d+`: literal letters, then digits.
#[derive(Debug, Clone, PartialEq)]
pub struct TaskIdentifierShape {
    prefix: String,
}

impl TaskIdentifierShape {
    /// `None` when the pattern is not a literal prefix followed by `\d+`.
    pub fn from_pattern(pattern: &str) -> Option<Self> {
        let (prefix, rest) = pattern.split_once("\\d")?;
        let literal = !prefix.is_empty()
            && prefix
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        (literal && rest == "+").then(|| Self {
            prefix: prefix.to_string(),
        })
    }

    pub fn identifier(&self, number: u32) -> String {
        format!("{}{number}", self.prefix)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_literal_prefix_followed_by_digits_is_understood() {
        let shape = TaskIdentifierShape::from_pattern("TASK-\\d+").unwrap();
        assert_eq!(shape.identifier(42), "TASK-42");
    }

    #[test]
    fn other_patterns_are_not() {
        assert_eq!(TaskIdentifierShape::from_pattern("(A|B)-\\d+"), None);
        assert_eq!(TaskIdentifierShape::from_pattern("\\d+"), None);
        assert_eq!(TaskIdentifierShape::from_pattern("TASK-\\d{3}"), None);
        assert_eq!(TaskIdentifierShape::from_pattern("nothing"), None);
    }
}
