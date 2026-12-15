//! The real `factory-gitlab` client against the simulator's router on a local port: the starting listing, then what an advance changed.

use std::path::Path;

use chrono::{Duration, Utc};
use factory_gitlab::GitlabClient;
use factory_simulator::http_api::simulator_router::simulator_router;
use factory_simulator::http_api::simulator_state::SimulatorState;
use factory_simulator::rules::advance::advance;
use factory_simulator::rules::starting_world::{StartingSize, starting_world};
use factory_simulator::world::simulated_setup::SimulatedSetup;

#[tokio::test]
async fn the_client_lists_the_starting_world_and_then_only_what_an_advance_changed() {
    let factory_yaml = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../factory.yaml");
    let factory = factory_config::load_factory(&factory_yaml).unwrap();
    let setup = SimulatedSetup::new(factory.clone()).unwrap();
    let started_at = Utc::now() - Duration::hours(1);
    let world = starting_world(&setup, &StartingSize::default(), 1, started_at);
    let issue_count = world.issues.len();
    assert!(issue_count > 400);
    let state = SimulatorState::new(world, setup);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(axum::serve(listener, simulator_router(state.clone())).into_future());
    let client = GitlabClient::new(&format!("http://{address}"), "any-token").unwrap();

    // Several pages of 100: every issue arrives once, closed ones included.
    let all = client
        .changed_issues(&factory.gitlab, &factory.feature_source, None)
        .await
        .unwrap();
    assert_eq!(all.len(), issue_count);
    assert!(all.iter().any(|issue| issue.work_item.state == "closed"));
    assert!(all.iter().any(|issue| !issue.features.is_empty()));
    // Every feature of the world is an open epic, with the reference the issues name it by.
    let epics = client.open_epics(&factory.gitlab).await.unwrap();
    assert!(!epics.is_empty());
    assert!(all.iter().flat_map(|issue| &issue.features).all(|feature| {
        epics
            .iter()
            .any(|epic| epic.source_ref == feature.source_ref)
    }));
    let stored = all
        .iter()
        .filter(|issue| {
            issue
                .work_item
                .labels
                .iter()
                .any(|label| label == "dev::backlog")
        })
        .count();
    assert_eq!(stored, 300);

    let in_review = all
        .iter()
        .find(|issue| {
            issue
                .work_item
                .labels
                .iter()
                .any(|label| label == "dev::review")
        })
        .unwrap();
    let project = &in_review.work_item.project_path;
    let changes = client
        .label_changes(in_review.work_item.id, project, in_review.work_item.iid)
        .await
        .unwrap();
    assert!(changes.iter().any(|change| change.label == "dev::review"));
    client
        .related_merge_requests(in_review.work_item.id, project, in_review.work_item.iid)
        .await
        .unwrap();

    // Nothing changed since the world started, so nothing is listed after that instant.
    let since = started_at + Duration::minutes(30);
    let unchanged = client
        .changed_issues(&factory.gitlab, &factory.feature_source, Some(since))
        .await
        .unwrap();
    assert!(unchanged.is_empty());

    let advanced_at = Utc::now();
    {
        let mut world = state.world.lock().unwrap();
        for _ in 0..2 {
            advance(&mut world, &state.setup, advanced_at);
        }
    }
    let changed = client
        .changed_issues(&factory.gitlab, &factory.feature_source, Some(since))
        .await
        .unwrap();
    assert!(!changed.is_empty() && changed.len() < issue_count);
    // Closing an issue is not a label event: a changed issue has a new label change or is closed.
    let mut with_new_label_change = 0;
    for issue in &changed {
        let changes = client
            .label_changes(
                issue.work_item.id,
                &issue.work_item.project_path,
                issue.work_item.iid,
            )
            .await
            .unwrap();
        let has_new = changes.iter().any(|change| change.changed_at >= since);
        with_new_label_change += usize::from(has_new);
        assert!(
            has_new || issue.work_item.state == "closed",
            "{}",
            issue.work_item.title
        );
    }
    assert!(with_new_label_change > 0);
}
