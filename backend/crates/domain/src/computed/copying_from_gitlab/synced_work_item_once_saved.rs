use crate::aggregates::feature::Feature;
use crate::aggregates::synced_work_item::SyncedWorkItem;
use crate::aggregates::synced_work_item::feature_membership::FeatureMembership;
use crate::aggregates::synced_work_item::label_change::LabelChange;
use crate::aggregates::synced_work_item::merge_request::MergeRequest;
use crate::computed::copying_from_gitlab::reading_of_work_item::ReadingOfWorkItem;

/// The synced work item kept once what was read about it is saved: the work item and its feature memberships are replaced,
/// its new label changes are added, and its merge requests are added or replaced.
/// `known_synced_work_item` is the one kept until then, `None` when this work item was never read.
pub fn synced_work_item_once_saved(
    known_synced_work_item: Option<SyncedWorkItem>,
    reading_of_work_item: &ReadingOfWorkItem,
) -> SyncedWorkItem {
    let (known_label_changes, known_merge_requests): (Vec<LabelChange>, Vec<MergeRequest>) =
        match known_synced_work_item {
            Some(SyncedWorkItem {
                label_changes,
                merge_requests,
                ..
            }) => (label_changes, merge_requests),
            None => (vec![], vec![]),
        };
    SyncedWorkItem {
        work_item: reading_of_work_item.work_item.clone(),
        label_changes: label_changes_once_saved(
            known_label_changes,
            &reading_of_work_item.label_changes,
        ),
        merge_requests: merge_requests_once_saved(
            known_merge_requests,
            &reading_of_work_item.merge_requests,
        ),
        feature_memberships: feature_memberships_once_saved(&reading_of_work_item.features),
    }
}

/// A change GitLab no longer tells, as those of a label deleted there, stays.
fn label_changes_once_saved(
    known_label_changes: Vec<LabelChange>,
    read_label_changes: &[LabelChange],
) -> Vec<LabelChange> {
    let mut label_changes: Vec<LabelChange> = known_label_changes;
    for read_label_change in read_label_changes {
        if !label_changes.contains(read_label_change) {
            label_changes.push(read_label_change.clone());
        }
    }
    label_changes
}

/// Of one that GitLab listed twice, while it moved from one page to the next, the last is kept.
fn merge_requests_once_saved(
    known_merge_requests: Vec<MergeRequest>,
    read_merge_requests: &[MergeRequest],
) -> Vec<MergeRequest> {
    let mut merge_requests: Vec<MergeRequest> = known_merge_requests;
    for read_merge_request in read_merge_requests {
        merge_requests
            .retain(|merge_request: &MergeRequest| merge_request.id != read_merge_request.id);
        merge_requests.push(read_merge_request.clone());
    }
    merge_requests
}

fn feature_memberships_once_saved(read_features: &[Feature]) -> Vec<FeatureMembership> {
    let mut feature_memberships: Vec<FeatureMembership> = vec![];
    for read_feature in read_features {
        let feature_membership: FeatureMembership = FeatureMembership {
            feature_id: read_feature.id.clone(),
        };
        if !feature_memberships.contains(&feature_membership) {
            feature_memberships.push(feature_membership);
        }
    }
    feature_memberships
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::*;

    /// `any_work_item` read with nothing about it.
    fn bare_reading() -> ReadingOfWorkItem {
        ReadingOfWorkItem {
            work_item: any_work_item(),
            label_changes: vec![],
            merge_requests: vec![],
            features: vec![],
        }
    }

    /// The synced work item after its first reading and this next one.
    fn once_both_are_saved(
        first_reading: &ReadingOfWorkItem,
        next_reading: &ReadingOfWorkItem,
    ) -> SyncedWorkItem {
        let known_synced_work_item: SyncedWorkItem =
            synced_work_item_once_saved(None, first_reading);
        synced_work_item_once_saved(Some(known_synced_work_item), next_reading)
    }

    #[test]
    fn a_work_item_never_read_before_is_kept_as_it_was_read() {
        let reading_of_work_item: ReadingOfWorkItem = ReadingOfWorkItem {
            label_changes: vec![added("dev::doing", december(8))],
            merge_requests: vec![merge_request_in("api")],
            features: vec![feature("41")],
            ..bare_reading()
        };
        assert_eq!(
            synced_work_item_once_saved(None, &reading_of_work_item),
            SyncedWorkItem {
                work_item: reading_of_work_item.work_item,
                label_changes: reading_of_work_item.label_changes,
                merge_requests: reading_of_work_item.merge_requests,
                feature_memberships: vec![FeatureMembership {
                    feature_id: "41".to_string()
                }],
            }
        );
    }

    #[test]
    fn a_work_item_read_again_is_as_it_was_read_last() {
        let first_reading: ReadingOfWorkItem = bare_reading();
        let next_reading: ReadingOfWorkItem = ReadingOfWorkItem {
            work_item: first_reading.work_item.clone().closed_on(december(9)),
            ..first_reading.clone()
        };
        assert_eq!(
            once_both_are_saved(&first_reading, &next_reading).work_item,
            next_reading.work_item
        );
    }

    #[test]
    fn a_new_label_change_comes_after_those_already_known() {
        let first_reading: ReadingOfWorkItem = ReadingOfWorkItem {
            label_changes: vec![added("dev::doing", december(8))],
            ..bare_reading()
        };
        let next_reading: ReadingOfWorkItem = ReadingOfWorkItem {
            label_changes: vec![
                added("dev::doing", december(8)),
                added("dev::review", december(9)),
            ],
            ..first_reading.clone()
        };
        assert_eq!(
            once_both_are_saved(&first_reading, &next_reading).label_changes,
            next_reading.label_changes
        );
    }

    #[test]
    fn a_label_change_gitlab_no_longer_tells_stays() {
        let first_reading: ReadingOfWorkItem = ReadingOfWorkItem {
            label_changes: vec![added("dev::doing", december(8))],
            ..bare_reading()
        };
        assert_eq!(
            once_both_are_saved(&first_reading, &bare_reading()).label_changes,
            first_reading.label_changes
        );
    }

    #[test]
    fn a_label_change_listed_twice_in_one_reading_is_kept_once() {
        let label_change: LabelChange = added("dev::doing", december(8));
        let reading_of_work_item: ReadingOfWorkItem = ReadingOfWorkItem {
            label_changes: vec![label_change.clone(), label_change.clone()],
            ..bare_reading()
        };
        assert_eq!(
            synced_work_item_once_saved(None, &reading_of_work_item).label_changes,
            [label_change]
        );
    }

    #[test]
    fn a_merge_request_read_again_replaces_the_one_that_was_known() {
        let open_merge_request: MergeRequest = merge_request_in("api");
        let abandoned_merge_request: MergeRequest = open_merge_request.clone().abandoned();
        let first_reading: ReadingOfWorkItem = ReadingOfWorkItem {
            merge_requests: vec![open_merge_request],
            ..bare_reading()
        };
        let next_reading: ReadingOfWorkItem = ReadingOfWorkItem {
            merge_requests: vec![abandoned_merge_request.clone()],
            ..bare_reading()
        };
        assert_eq!(
            once_both_are_saved(&first_reading, &next_reading).merge_requests,
            [abandoned_merge_request]
        );
    }

    #[test]
    fn a_merge_request_that_is_not_read_again_stays() {
        let first_reading: ReadingOfWorkItem = ReadingOfWorkItem {
            merge_requests: vec![merge_request_in("api")],
            ..bare_reading()
        };
        let next_reading: ReadingOfWorkItem = ReadingOfWorkItem {
            merge_requests: vec![merge_request_in("web")],
            ..bare_reading()
        };
        assert_eq!(
            once_both_are_saved(&first_reading, &next_reading).merge_requests,
            [first_reading.merge_requests, next_reading.merge_requests].concat()
        );
    }

    #[test]
    fn a_merge_request_listed_twice_in_one_reading_is_kept_as_it_was_listed_last() {
        let open_merge_request: MergeRequest = merge_request_in("api");
        let abandoned_merge_request: MergeRequest = open_merge_request.clone().abandoned();
        let reading_of_work_item: ReadingOfWorkItem = ReadingOfWorkItem {
            merge_requests: vec![open_merge_request, abandoned_merge_request.clone()],
            ..bare_reading()
        };
        assert_eq!(
            synced_work_item_once_saved(None, &reading_of_work_item).merge_requests,
            [abandoned_merge_request]
        );
    }

    #[test]
    fn a_work_item_that_changed_feature_belongs_only_to_the_new_one() {
        let first_reading: ReadingOfWorkItem = ReadingOfWorkItem {
            features: vec![feature("41")],
            ..bare_reading()
        };
        let next_reading: ReadingOfWorkItem = ReadingOfWorkItem {
            features: vec![feature("52")],
            ..bare_reading()
        };
        assert_eq!(
            once_both_are_saved(&first_reading, &next_reading).feature_memberships,
            [FeatureMembership {
                feature_id: "52".to_string()
            }]
        );
    }
}
