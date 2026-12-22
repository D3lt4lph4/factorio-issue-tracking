//! Per feature: how many member items are released, how many are still open (and of those, not started), and where it is stuck.
//! Stored items and items on no line count as open and not started; they never make a feature stuck.

use std::collections::HashMap;

use factory_domain::feature::Feature;
use serde::Serialize;
use ts_rs::TS;

use crate::floor_snapshot::LineFloor;
use crate::item_age::{AgeTone, age_ratio};

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct FeatureProgress {
    #[ts(type = "number")]
    pub feature_id: i64,
    pub title: String,
    pub web_url: Option<String>,
    pub released: u32,
    /// Open member items: at a step, in a storage, or on no line.
    pub open: u32,
    /// Of the open members, those not started yet: in a storage or on no line.
    pub not_started: u32,
    /// Set when a member on the floor is beyond twice its expected time: the step of the member with the worst ratio.
    pub stuck: Option<StuckAt>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct StuckAt {
    pub line_key: String,
    pub step_label: String,
}

/// Features in the order given. `released_by_feature` maps a feature id to its released member count,
/// `strays_by_feature` to the count of its open members on no line (spilled or ore) or set aside in a parked tank.
pub fn feature_progress(
    features: &[Feature],
    lines: &[LineFloor],
    released_by_feature: &HashMap<i64, u32>,
    strays_by_feature: &HashMap<i64, u32>,
) -> Vec<FeatureProgress> {
    features
        .iter()
        .map(|feature| {
            let members = lines.iter().flat_map(|line| {
                line.stations.iter().flat_map(move |station| {
                    station
                        .items
                        .iter()
                        .filter(|item| item.features.contains(&feature.id))
                        .map(move |item| (line, station, item))
                })
            });
            let not_started = lines
                .iter()
                .filter_map(|line| line.storage.as_ref())
                .flat_map(|storage| &storage.items)
                .filter(|item| item.features.contains(&feature.id))
                .count() as u32
                + strays_by_feature.get(&feature.id).copied().unwrap_or(0);
            let mut open = not_started;
            let mut any_beyond = false;
            let mut worst: Option<(f64, StuckAt)> = None;
            for (line, station, item) in members {
                open += 1;
                any_beyond |= item.tone == AgeTone::Beyond;
                let ratio = age_ratio(item.days_in_step, item.expected_days);
                if worst
                    .as_ref()
                    .is_none_or(|(worst_ratio, _)| ratio > *worst_ratio)
                {
                    worst = Some((
                        ratio,
                        StuckAt {
                            line_key: line.key.clone(),
                            step_label: station.step_label.clone(),
                        },
                    ));
                }
            }
            FeatureProgress {
                feature_id: feature.id,
                title: feature.title.clone(),
                web_url: feature.web_url.clone(),
                released: released_by_feature.get(&feature.id).copied().unwrap_or(0),
                open,
                not_started,
                stuck: worst.filter(|_| any_beyond).map(|(_, at)| at),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::floor_snapshot::{FloorItem, StationFloor};
    use crate::item_age::age_tone;
    use crate::item_schedule::ItemSchedule;
    use crate::station_load::ItemPlace;
    use crate::station_state::{BeltState, StationState};
    use crate::storage_floor::{StorageFloor, StoredItem};
    use crate::test_fixtures::at;

    fn feature(id: i64) -> Feature {
        Feature {
            id,
            source_ref: id.to_string(),
            title: format!("Feature {id}"),
            web_url: None,
            state: None,
            synced_at: at(7, 0),
        }
    }

    fn item(features: &[i64], days_in_step: f64, expected_days: f64) -> FloorItem {
        FloorItem {
            work_item_id: 1,
            iid: 1,
            project_path: "p".to_string(),
            title: "t".to_string(),
            web_url: "u".to_string(),
            assignees: vec![],
            features: features.to_vec(),
            client: None,
            days_in_step,
            expected_days,
            tone: age_tone(days_in_step, expected_days),
            schedule: ItemSchedule::None,
            warnings: vec![],
            place: ItemPlace::InWork,
            merge_requests: vec![],
        }
    }

    fn station(label: &str, items: Vec<FloorItem>) -> StationFloor {
        StationFloor {
            step_label: label.to_string(),
            state: StationState::Running,
            belt: BeltState::Moving,
            items,
            lacking_requirement: 0,
        }
    }

    fn floor() -> Vec<LineFloor> {
        vec![LineFloor {
            key: "dev".to_string(),
            stations: vec![
                // Feature 1: beyond (11 of 4) at doing, worse ratio (6 of 2) at review.
                station(
                    "dev::doing",
                    vec![item(&[1], 11.0, 4.0), item(&[2], 1.0, 4.0)],
                ),
                station("dev::review", vec![item(&[1, 2], 6.0, 2.0)]),
                // Feature 2 also has a member up to twice its time only elsewhere.
                station("dev::test", vec![item(&[3], 5.0, 3.0)]),
            ],
            exits: vec![],
            released: 0,
            silo: crate::silo::Silo {
                loading: None,
                loading_items: vec![],
                launched: vec![],
                total: 0,
            },
            spilled: vec![],
            parked: vec![],
            storage: Some(StorageFloor {
                name: "Backlog".to_string(),
                label: "dev::backlog".to_string(),
                capacity: None,
                count: 2,
                overflowing: false,
                items: vec![stored(&[4]), stored(&[1, 4])],
            }),
        }]
    }

    fn stored(features: &[i64]) -> StoredItem {
        StoredItem {
            work_item_id: 9,
            iid: 9,
            project_path: "p".to_string(),
            title: "t".to_string(),
            web_url: "u".to_string(),
            assignees: vec![],
            features: features.to_vec(),
            client: None,
            priority: None,
            days_in_storage: 40.0,
            warnings: vec![],
        }
    }

    #[test]
    fn stored_members_are_open_and_not_started_but_never_stuck() {
        let progress = feature_progress(
            &[feature(4), feature(1)],
            &floor(),
            &HashMap::new(),
            &HashMap::new(),
        );
        assert_eq!((progress[0].open, progress[0].not_started), (2, 2));
        assert_eq!(progress[0].stuck, None);
        assert_eq!((progress[1].open, progress[1].not_started), (3, 1));
    }

    #[test]
    fn stuck_where_the_worst_member_is() {
        let progress = feature_progress(
            &[feature(1)],
            &floor(),
            &HashMap::from([(1, 3)]),
            &HashMap::new(),
        );
        assert_eq!(progress[0].released, 3);
        assert_eq!(progress[0].open, 3);
        assert_eq!(
            progress[0].stuck,
            Some(StuckAt {
                line_key: "dev".to_string(),
                step_label: "dev::review".to_string()
            })
        );
    }

    #[test]
    fn up_to_twice_is_not_stuck() {
        let progress = feature_progress(&[feature(3)], &floor(), &HashMap::new(), &HashMap::new());
        assert_eq!(progress[0].open, 1);
        assert_eq!(progress[0].released, 0);
        assert_eq!(progress[0].stuck, None);
    }

    #[test]
    fn members_on_no_line_are_open_and_not_started() {
        // Feature 4 has two stored members; three more are on no line. Feature 9 has only strays.
        let strays = HashMap::from([(4, 3), (9, 2)]);
        let progress = feature_progress(
            &[feature(4), feature(9)],
            &floor(),
            &HashMap::new(),
            &strays,
        );
        assert_eq!((progress[0].open, progress[0].not_started), (5, 5));
        assert_eq!((progress[1].open, progress[1].not_started), (2, 2));
        assert_eq!(progress[1].stuck, None);
    }

    #[test]
    fn feature_without_members_on_the_floor() {
        let progress = feature_progress(
            &[feature(9)],
            &floor(),
            &HashMap::from([(9, 2)]),
            &HashMap::new(),
        );
        assert_eq!(
            (
                progress[0].released,
                progress[0].open,
                progress[0].stuck.clone()
            ),
            (2, 0, None)
        );
    }
}
