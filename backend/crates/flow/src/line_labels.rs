//! Every label a line declares: those of its steps, its exits, its storage and its parked tanks.

use factory_domain::line::Line;

/// The category is not one of them: it says which work items the line takes, not where they are on it.
pub fn line_labels(line: &Line) -> impl Iterator<Item = &String> {
    line.steps
        .iter()
        .map(|step| &step.label)
        .chain(line.exits.iter().map(|exit| &exit.label))
        .chain(line.storage.iter().map(|storage| &storage.label))
        .chain(line.parked.iter().map(|parked_tank| &parked_tank.label))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::{
        ends, line, step, with_category, with_exit, with_parked, with_storage,
    };

    #[test]
    fn the_labels_of_a_line_are_those_of_its_steps_exits_storage_and_parked_tanks() {
        let bare_line = line("dev", vec![step("dev::doing", 1, 1.0)], ends());
        let line_with_exit = with_exit(bare_line, "dev::wont-do");
        let line_with_storage = with_storage(line_with_exit, "dev::backlog", None);
        let line_with_parked_tank = with_parked(line_with_storage, "dev::on-hold");
        let whole_line = with_category(line_with_parked_tank, "cat::dev");
        assert_eq!(
            line_labels(&whole_line).collect::<Vec<_>>(),
            vec!["dev::doing", "dev::wont-do", "dev::backlog", "dev::on-hold"]
        );
    }
}
