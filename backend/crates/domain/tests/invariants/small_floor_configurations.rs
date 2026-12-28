//! Every floor configuration of a small size, as the owner could write it, sound or not: which main label each line has,
//! which work items it is restricted to, which parts it has, and the priority between the main labels.

use factory_domain::aggregates::floor_configuration::written_floor_configuration::{
    WrittenClient, WrittenExit, WrittenFloorConfiguration, WrittenLine, WrittenLineOnly,
    WrittenOre, WrittenParkedTank, WrittenStorage,
};

use crate::every_sequence::every_sequence_of_lengths;
use crate::sound_floor_configuration::{FACTORY_NAME, sound_floor_configuration, sound_line};

pub const MAIN_LABELS: [&str; 3] = ["main::red", "main::green", "main::blue"];
const CLIENT_KEYS: [&str; 2] = ["north", "south"];
pub const EXIT_LABEL: &str = "place::exit";
pub const STORAGE_LABEL: &str = "place::storage";
pub const PARKED_LABEL: &str = "place::parked";

/// Which parts a line has beside its one step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LineParts {
    StepOnly,
    /// An exit, a storage and a parked tank as well. Every such line gives them the same labels.
    EveryPart,
}

/// The largest configuration enumerated; every smaller one is too.
pub struct LargestSize {
    pub line_count: usize,
    pub main_label_count: usize,
    pub client_count: usize,
    /// What each line may be, chosen for each line apart.
    pub line_parts_choices: Vec<LineParts>,
}

impl LargestSize {
    /// The labels that decide which line takes a work item: the main labels, then those of the clients.
    pub fn labels_deciding_the_line(&self) -> Vec<String> {
        let main_labels: Vec<String> = MAIN_LABELS[..self.main_label_count]
            .iter()
            .map(|main_label: &&str| main_label.to_string())
            .collect();
        let client_labels: Vec<String> = CLIENT_KEYS[..self.client_count]
            .iter()
            .map(|client_key: &&str| client_label(client_key))
            .collect();
        [main_labels, client_labels].concat()
    }
}

/// Three lines, first with three main labels, to have every priority between three, then with two clients. Both at once
/// are left out for the time they take: three lines with three main labels share none, so no restriction tells them apart.
pub fn sizes_of_many_restrictions() -> [LargestSize; 2] {
    [(3, 0), (2, 2)].map(
        |(main_label_count, client_count): (usize, usize)| LargestSize {
            line_count: 3,
            main_label_count,
            client_count,
            line_parts_choices: vec![LineParts::StepOnly],
        },
    )
}

/// What one line of a small configuration is, all the rest being the same for every line.
#[derive(Clone)]
pub struct SmallLine {
    pub main_label: &'static str,
    pub written_line_only: Option<WrittenLineOnly>,
    pub line_parts: LineParts,
}

/// Lazily, since there may be tens of thousands.
pub fn every_small_floor_configuration(
    largest_size: &LargestSize,
) -> impl Iterator<Item = WrittenFloorConfiguration> {
    let main_label_priorities: Vec<Vec<&str>> =
        every_main_label_priority(&MAIN_LABELS[..largest_size.main_label_count]);
    every_sequence_of_lengths(&every_small_line(largest_size), 1, largest_size.line_count)
        .into_iter()
        .flat_map(move |small_lines: Vec<SmallLine>| {
            main_label_priorities
                .clone()
                .into_iter()
                .map(move |main_label_priority: Vec<&str>| {
                    written_floor_configuration(&small_lines, &main_label_priority)
                })
        })
}

fn every_small_line(largest_size: &LargestSize) -> Vec<SmallLine> {
    let mut small_lines: Vec<SmallLine> = vec![];
    for main_label in &MAIN_LABELS[..largest_size.main_label_count] {
        for written_line_only in every_restriction(&CLIENT_KEYS[..largest_size.client_count]) {
            for line_parts in &largest_size.line_parts_choices {
                small_lines.push(SmallLine {
                    main_label,
                    written_line_only: written_line_only.clone(),
                    line_parts: *line_parts,
                });
            }
        }
    }
    small_lines
}

/// None at all, then by client, by e-mail, and by both.
fn every_restriction(client_keys: &[&str]) -> Vec<Option<WrittenLineOnly>> {
    let mut client_choices: Vec<Option<String>> = vec![None];
    client_choices.extend(
        client_keys
            .iter()
            .map(|client_key: &&str| Some(client_key.to_string())),
    );
    let mut restrictions: Vec<Option<WrittenLineOnly>> = vec![];
    for client in client_choices {
        for by_email in [None, Some(true), Some(false)] {
            // The checks refuse an `only` that restricts nothing.
            let restricts_nothing: bool = client.is_none() && by_email.is_none();
            restrictions.push((!restricts_nothing).then(|| WrittenLineOnly {
                client: client.clone(),
                by_email,
            }));
        }
    }
    restrictions
}

/// Every order of every part of the main labels, the empty list included.
fn every_main_label_priority(main_labels: &[&'static str]) -> Vec<Vec<&'static str>> {
    every_sequence_of_lengths(main_labels, 0, main_labels.len())
        .into_iter()
        .filter(|main_label_priority: &Vec<&str>| lists_each_once(main_label_priority))
        .collect()
}

fn lists_each_once(main_labels: &[&str]) -> bool {
    main_labels
        .iter()
        .enumerate()
        .all(|(list_position, main_label): (usize, &&str)| {
            !main_labels[..list_position].contains(main_label)
        })
}

/// The lines in one factory, where the ore lies too, so that a work item no line holds is seen.
pub fn written_floor_configuration(
    small_lines: &[SmallLine],
    main_label_priority: &[&str],
) -> WrittenFloorConfiguration {
    WrittenFloorConfiguration {
        main_label_priority: main_label_priority
            .iter()
            .map(|main_label: &&str| main_label.to_string())
            .collect(),
        written_ore: Some(WrittenOre {
            factory_name: FACTORY_NAME.to_string(),
        }),
        clients: CLIENT_KEYS
            .iter()
            .map(|client_key: &&str| (client_key.to_string(), written_client(client_key)))
            .collect(),
        ..sound_floor_configuration(small_lines.iter().map(written_line).collect())
    }
}

fn written_line(small_line: &SmallLine) -> WrittenLine {
    let has_every_part: bool = small_line.line_parts == LineParts::EveryPart;
    WrittenLine {
        only: small_line.written_line_only.clone(),
        exits: Vec::from_iter(has_every_part.then(|| WrittenExit {
            name: "Exit".to_string(),
            label: EXIT_LABEL.to_string(),
        })),
        storage: has_every_part.then(|| WrittenStorage {
            name: "Storage".to_string(),
            label: STORAGE_LABEL.to_string(),
            capacity: None,
            priority_prefix: None,
        }),
        parked_tanks: Vec::from_iter(has_every_part.then(|| WrittenParkedTank {
            name: "Parked".to_string(),
            label: PARKED_LABEL.to_string(),
        })),
        ..sound_line(small_line.main_label)
    }
}

fn written_client(client_key: &str) -> WrittenClient {
    WrittenClient {
        name: client_key.to_string(),
        label: Some(client_label(client_key)),
        projects: vec![],
    }
}

/// The label that gives a work item to the client.
fn client_label(client_key: &str) -> String {
    format!("client::{client_key}")
}
