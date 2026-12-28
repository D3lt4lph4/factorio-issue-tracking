//! Every way a few lines, each in one of two factories, end or feed one another, sound or not.

use factory_domain::aggregates::floor_configuration::written_floor_configuration::{
    WrittenFactory, WrittenFloorConfiguration, WrittenLine,
};
use factory_domain::computed::floor_plan::FloorConfiguration;
use factory_domain::computed::floor_plan::line_destination::LineDestination;
use factory_domain::computed::floor_plan::line_plan::Line;

use crate::every_sequence::every_sequence;
use crate::small_floor_configurations::{
    LineParts, MAIN_LABELS, SmallLine, written_floor_configuration,
};

const LARGEST_LINE_COUNT: usize = MAIN_LABELS.len();
/// Each factory with the zone it stands in.
const FACTORY_ZONES: [(&str, &str); 2] = [("Main", "A1"), ("Annex", "B1")];

/// Where a line stands and where its work items go.
#[derive(Clone)]
struct FeedingLine {
    factory_name: &'static str,
    /// `None` for a line that ends.
    fed_line_key: Option<String>,
}

/// Only the factories a line stands in are listed: one without a line is refused, whatever feeds what.
pub fn every_small_feeding_configuration() -> Vec<WrittenFloorConfiguration> {
    (1..=LARGEST_LINE_COUNT)
        .flat_map(|line_count: usize| every_sequence(&every_feeding_line(line_count), line_count))
        .map(|feeding_lines: Vec<FeedingLine>| written_feeding_configuration(&feeding_lines))
        .collect()
}

/// In each factory, ending or feeding any line, itself included, or the one after the last, which does not exist.
fn every_feeding_line(line_count: usize) -> Vec<FeedingLine> {
    let mut feeding_lines: Vec<FeedingLine> = vec![];
    for (factory_name, _) in FACTORY_ZONES {
        feeding_lines.push(FeedingLine {
            factory_name,
            fed_line_key: None,
        });
        for line_number in 1..=line_count + 1 {
            feeding_lines.push(FeedingLine {
                factory_name,
                fed_line_key: Some(format!("line-{line_number}")),
            });
        }
    }
    feeding_lines
}

fn written_feeding_configuration(feeding_lines: &[FeedingLine]) -> WrittenFloorConfiguration {
    let small_lines: Vec<SmallLine> = MAIN_LABELS[..feeding_lines.len()]
        .iter()
        .map(|main_label: &&'static str| SmallLine {
            main_label,
            written_line_only: None,
            line_parts: LineParts::StepOnly,
        })
        .collect();
    let mut written_floor_configuration: WrittenFloorConfiguration =
        written_floor_configuration(&small_lines, &[]);
    written_floor_configuration.written_ore = None;
    written_floor_configuration.written_factories = FACTORY_ZONES
        .iter()
        .filter(|(factory_name, _): &&(&str, &str)| {
            feeding_lines
                .iter()
                .any(|feeding_line: &FeedingLine| feeding_line.factory_name == *factory_name)
        })
        .map(|(factory_name, zone): &(&str, &str)| WrittenFactory {
            name: factory_name.to_string(),
            zone: zone.to_string(),
            flows: None,
        })
        .collect();
    let written_lines: Vec<&mut WrittenLine> =
        written_floor_configuration.lines.values_mut().collect();
    for (written_line, feeding_line) in written_lines.into_iter().zip(feeding_lines) {
        stand_and_feed(written_line, feeding_line);
    }
    written_floor_configuration
}

fn stand_and_feed(written_line: &mut WrittenLine, feeding_line: &FeedingLine) {
    written_line.factory_name = Some(feeding_line.factory_name.to_string());
    if let Some(fed_line_key) = &feeding_line.fed_line_key {
        written_line.feeds = Some(fed_line_key.clone());
        written_line.ends_at = None;
    }
}

/// `None` for a line that ends.
pub fn fed_line<'a>(
    floor_configuration: &'a FloorConfiguration,
    feeding_line: &Line,
) -> Option<&'a Line> {
    let LineDestination::Feeds { line_key }: &LineDestination = &feeding_line.destination else {
        return None;
    };
    floor_configuration
        .lines
        .iter()
        .find(|line: &&Line| &line.key == line_key)
}

/// Where each line stands and what it feeds, for the message of a failed test.
pub fn readable_feeding_configuration(floor_configuration: &FloorConfiguration) -> String {
    let readable_lines: Vec<String> = floor_configuration
        .lines
        .iter()
        .map(|line: &Line| {
            let destination_words: String = match &line.destination {
                LineDestination::Feeds { line_key } => format!("feeds {line_key}"),
                LineDestination::EndsAt { final_state } => format!("ends at {final_state}"),
            };
            format!(
                "  {}: in factory {}, {destination_words}",
                line.key, line.factory_name
            )
        })
        .collect();
    format!("floor configuration:\n{}", readable_lines.join("\n"))
}
