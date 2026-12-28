use std::collections::BTreeSet;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use super::answered_floor_configuration::AnsweredFloorConfiguration;
use super::asked_work_item::AskedWorkItem;

/// Names another folder of answers than the committed one, to compare the code with a changed model.
const ANSWERS_FOLDER_VARIABLE: &str = "MODEL_ANSWERS_FOLDER";

const FILE_NAMES: [&str; 4] = [
    "three_main_labels.txt",
    "two_clients_on_three_lines.txt",
    "client_and_email_on_three_lines.txt",
    "every_restriction_on_two_lines.txt",
];

/// What the model answers for every case of one small size, as TLC wrote it out: one row for each work item, then one
/// for each configuration, then the number of configurations. `model/tla/README.md` describes the rows.
pub struct ModelAnswersFile {
    pub asked_work_items: Vec<AskedWorkItem>,
    pub answered_floor_configurations: Vec<AnsweredFloorConfiguration>,
}

pub fn every_model_answers_file() -> impl Iterator<Item = ModelAnswersFile> {
    let folder: PathBuf = answers_folder();
    FILE_NAMES.into_iter().map(move |file_name: &str| {
        let path: PathBuf = folder.join(file_name);
        let text: String = std::fs::read_to_string(&path)
            .unwrap_or_else(|error: std::io::Error| panic!("reading {}: {error}", path.display()));
        ModelAnswersFile::parse(&text)
    })
}

fn answers_folder() -> PathBuf {
    let other_folder: Option<OsString> = std::env::var_os(ANSWERS_FOLDER_VARIABLE);
    match other_folder {
        Some(folder) => PathBuf::from(folder),
        None => Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../model/tla/runs/answers"),
    }
}

impl ModelAnswersFile {
    /// Every client of the model, each once: some work item belongs to each.
    pub fn client_keys(&self) -> Vec<&str> {
        let client_keys: BTreeSet<&str> = self
            .asked_work_items
            .iter()
            .filter_map(|asked_work_item: &AskedWorkItem| asked_work_item.client_key.as_deref())
            .collect();
        Vec::from_iter(client_keys)
    }

    /// Panics on a row it does not understand, and on a file that was cut short.
    fn parse(text: &str) -> ModelAnswersFile {
        let mut asked_work_items: Vec<AskedWorkItem> = vec![];
        let mut answered_floor_configurations: Vec<AnsweredFloorConfiguration> = vec![];
        let mut announced_configuration_count: Option<usize> = None;
        for row in text.lines() {
            assert!(
                announced_configuration_count.is_none(),
                "a row after the end: {row}"
            );
            let columns: Vec<&str> = row.split(" | ").collect();
            match columns.as_slice() {
                ["work item", number, columns @ ..] => {
                    asked_work_items.push(AskedWorkItem::parse(columns));
                    assert_eq!(*number, asked_work_items.len().to_string(), "{row}");
                }
                ["configuration", columns @ ..] => answered_floor_configurations.push(
                    AnsweredFloorConfiguration::parse(columns, asked_work_items.len()),
                ),
                ["end", configuration_count] => {
                    announced_configuration_count = Some(
                        configuration_count
                            .parse()
                            .expect("the end gives a number of configurations"),
                    );
                }
                _ => panic!("not a row of answers: {row}"),
            }
        }
        assert_eq!(
            announced_configuration_count,
            Some(answered_floor_configurations.len()),
            "the file does not hold the number of configurations that TLC wrote out"
        );
        ModelAnswersFile {
            asked_work_items,
            answered_floor_configurations,
        }
    }
}
