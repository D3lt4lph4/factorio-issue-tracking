//! Per feature: how many member items are released, how many are still open on the floor, and where it is stuck.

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
    /// Member items open at a step of a line.
    pub open: u32,
    /// Set when a member on the floor is beyond twice its expected time: the step of the member with the worst ratio.
    pub stuck: Option<StuckAt>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct StuckAt {
    pub line_key: String,
    pub step_label: String,
}

/// Features in the order given; `released_by_feature` maps a feature id to its released member count.
pub fn feature_progress(
    features: &[Feature],
    lines: &[LineFloor],
    released_by_feature: &HashMap<i64, u32>,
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
            let mut open = 0;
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
        }]
    }

    #[test]
    fn stuck_where_the_worst_member_is() {
        let progress = feature_progress(&[feature(1)], &floor(), &HashMap::from([(1, 3)]));
        assert_eq!(progress[0].released, 3);
        assert_eq!(progress[0].open, 2);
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
        let progress = feature_progress(&[feature(3)], &floor(), &HashMap::new());
        assert_eq!(progress[0].open, 1);
        assert_eq!(progress[0].released, 0);
        assert_eq!(progress[0].stuck, None);
    }

    #[test]
    fn feature_without_members_on_the_floor() {
        let progress = feature_progress(&[feature(9)], &floor(), &HashMap::from([(9, 2)]));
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
