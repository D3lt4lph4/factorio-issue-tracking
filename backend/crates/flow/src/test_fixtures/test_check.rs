use factory_domain::aggregates::floor_configuration::check::Check;

/// A check applying to every line, that looks for its own name unless told otherwise.
pub fn check(name: &str) -> Check {
    Check {
        name: name.to_string(),
        applies_to: "all".to_string(),
        pattern: name.to_string(),
    }
}

pub trait CheckBuilder {
    fn matching(self, pattern: &str) -> Self;
    fn applying_to_line(self, line_key: &str) -> Self;
}

impl CheckBuilder for Check {
    fn matching(mut self, pattern: &str) -> Self {
        self.pattern = pattern.to_string();
        self
    }

    fn applying_to_line(mut self, line_key: &str) -> Self {
        self.applies_to = line_key.to_string();
        self
    }
}
