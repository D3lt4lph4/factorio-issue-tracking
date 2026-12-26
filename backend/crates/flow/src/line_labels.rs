//! Every label a line declares: those of its steps, its exits, its storage and its parked tanks.

use factory_domain::label::Label;
use factory_domain::line::Exit;
use factory_domain::line::Line;
use factory_domain::line::ParkedTank;
use factory_domain::step::Step;
use factory_domain::storage::Storage;

/// The category is not one of them: it says which work items the line takes, not where they are on it.
pub fn line_labels(line: &Line) -> impl Iterator<Item = &Label> {
    line.steps
        .iter()
        .map(|step: &Step| &step.label)
        .chain(line.exits.iter().map(|exit: &Exit| &exit.label))
        .chain(line.storage.iter().map(|storage: &Storage| &storage.label))
        .chain(
            line.parked
                .iter()
                .map(|parked_tank: &ParkedTank| &parked_tank.label),
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::*;

    #[test]
    fn the_labels_of_a_line_are_those_of_its_steps_exits_storage_and_parked_tanks() {
        let bare_line: Line = line("dev").with_step(step("dev::doing"));
        let line_with_exit: Line = bare_line.with_exit("dev::wont-do");
        let line_with_storage: Line = line_with_exit.with_storage("dev::backlog");
        let line_with_parked_tank: Line = line_with_storage.with_parked_tank("dev::on-hold");
        let whole_line: Line = line_with_parked_tank.in_category("cat::dev");
        let label_texts: Vec<&str> = line_labels(&whole_line).map(Label::as_str).collect();
        assert_eq!(
            label_texts,
            vec!["dev::doing", "dev::wont-do", "dev::backlog", "dev::on-hold"]
        );
    }
}
