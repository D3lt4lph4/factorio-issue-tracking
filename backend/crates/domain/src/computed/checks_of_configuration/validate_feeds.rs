use crate::computed::floor_plan::line_destination::LineDestination;
use crate::computed::floor_plan::line_plan::LinePlan;

use crate::computed::checks_of_configuration::configuration_fault::ConfigurationFault;
use crate::computed::checks_of_configuration::configuration_place::ConfigurationPlace;
use crate::computed::checks_of_configuration::placed_fault::PlacedFault;
use crate::computed::checks_of_configuration::validated::{Validated, sound_unless};

/// Every `feeds` names another existing line, and following `feeds` never loops back.
pub fn validate_feeds(lines: &[LinePlan]) -> Validated<()> {
    refuse_invalid_targets(lines)?;
    refuse_cycles(lines)
}

fn refuse_invalid_targets(lines: &[LinePlan]) -> Validated<()> {
    let mut placed_faults: Vec<PlacedFault> = vec![];
    for line in lines {
        if let LineDestination::Feeds {
            line_key: target_line_key,
        } = &line.destination
        {
            let feeds_place: ConfigurationPlace = ConfigurationPlace::line(&line.key).key("feeds");
            if target_line_key == &line.key {
                placed_faults.push(
                    ConfigurationFault::FeedsItself {
                        line_key: line.key.clone(),
                    }
                    .at(feeds_place),
                );
            } else if !lines
                .iter()
                .any(|other: &LinePlan| &other.key == target_line_key)
            {
                placed_faults.push(
                    ConfigurationFault::FeedsUnknownLine {
                        line_key: line.key.clone(),
                        target_line_key: target_line_key.clone(),
                    }
                    .at(feeds_place),
                );
            }
        }
    }
    sound_unless(placed_faults)
}

/// The way from a line through the lines it feeds, when it comes back to a line already passed.
struct FeedsLoop<'a> {
    /// In the order passed; the last one is the first met twice.
    line_keys_followed: Vec<&'a str>,
    /// The line whose `feeds` goes back.
    closing_line_key: &'a str,
}

/// Follows `feeds` from every line; every target must exist. A cycle is reported once, at the line that closes it.
fn refuse_cycles(lines: &[LinePlan]) -> Validated<()> {
    let mut placed_faults: Vec<PlacedFault> = vec![];
    let mut line_keys_of_reported_cycles: Vec<&str> = vec![];
    for feeds_loop in lines
        .iter()
        .filter_map(|start_line: &LinePlan| feeds_loop(start_line, lines))
    {
        let already_reported: bool = feeds_loop
            .line_keys_followed
            .iter()
            .any(|line_key: &&str| line_keys_of_reported_cycles.contains(line_key));
        if already_reported {
            continue;
        }
        placed_faults.push(
            ConfigurationFault::FeedsCycle {
                cycle: cycle_text(&feeds_loop.line_keys_followed),
            }
            .at(ConfigurationPlace::line(feeds_loop.closing_line_key).key("feeds")),
        );
        line_keys_of_reported_cycles.extend(feeds_loop.line_keys_followed);
    }
    sound_unless(placed_faults)
}

/// `None` when the way from the line ends.
fn feeds_loop<'a>(start_line: &'a LinePlan, lines: &'a [LinePlan]) -> Option<FeedsLoop<'a>> {
    let mut line_keys_followed: Vec<&str> = vec![start_line.key.as_str()];
    let mut followed_line: &LinePlan = start_line;
    while let LineDestination::Feeds {
        line_key: target_line_key,
    } = &followed_line.destination
    {
        let loops_back: bool = line_keys_followed.contains(&target_line_key.as_str());
        line_keys_followed.push(target_line_key);
        if loops_back {
            return Some(FeedsLoop {
                line_keys_followed,
                closing_line_key: &followed_line.key,
            });
        }
        followed_line = lines
            .iter()
            .find(|other: &&LinePlan| &other.key == target_line_key)
            .expect("feeds target exists");
    }
    None
}

/// For example "`a` -> `b` -> `a`".
fn cycle_text(line_keys: &[&str]) -> String {
    line_keys
        .iter()
        .map(|line_key: &&str| format!("`{line_key}`"))
        .collect::<Vec<_>>()
        .join(" -> ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::computed::checks_of_configuration::test_line::{LineBuilder, line};
    use crate::computed::checks_of_configuration::test_refused_configuration::RefusedConfiguration;

    #[test]
    fn a_chain_of_lines_whose_last_ends_is_accepted() {
        let lines: [LinePlan; 3] = [line("a").feeding("b"), line("b").feeding("c"), line("c")];
        assert!(validate_feeds(&lines).is_ok());
    }

    #[test]
    fn a_line_feeding_an_unknown_line_is_rejected_naming_it() {
        let configuration_fault: ConfigurationFault =
            validate_feeds(&[line("a").feeding("nowhere")]).only_fault();
        assert!(configuration_fault.to_string().contains("`nowhere`"));
    }

    #[test]
    fn a_line_feeding_itself_is_rejected() {
        let configuration_fault: ConfigurationFault =
            validate_feeds(&[line("a").feeding("a")]).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::FeedsItself { .. }
        ));
    }

    #[test]
    fn a_cycle_of_lines_is_rejected_naming_every_line() {
        let lines: [LinePlan; 3] = [
            line("a").feeding("b"),
            line("b").feeding("c"),
            line("c").feeding("a"),
        ];
        let configuration_fault: ConfigurationFault = validate_feeds(&lines).only_fault();
        assert!(matches!(
            configuration_fault,
            ConfigurationFault::FeedsCycle { .. }
        ));
        assert!(
            configuration_fault
                .to_string()
                .contains("`a` -> `b` -> `c` -> `a`")
        );
    }
}
