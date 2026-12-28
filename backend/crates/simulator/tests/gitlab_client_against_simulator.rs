//! The real `factory-gitlab` client against the simulator's router on a local port: the starting listing, then what an advance changed.

use axum::Router;
use factory_application::ports::gitlab_reader::Issue;
use factory_domain::aggregates::feature::FeatureAtSource;
use factory_domain::aggregates::floor_configuration::gitlab_scope_part::GitlabScopePart;
use factory_simulator::world::World;
use std::net::SocketAddr;
use std::path::Path;
use std::path::PathBuf;
use tokio::net::TcpListener;

use chrono::{DateTime, Duration, Utc};
use factory_domain::aggregates::synced_work_item::label_change::LabelChange;
use factory_domain::computed::copying_from_gitlab::what_to_read_from_gitlab::IssuesToRead;
use factory_domain::computed::floor_plan::FloorConfiguration;
use factory_domain::label::Label;
use factory_gitlab::GitlabClient;
use factory_simulator::gitlab_layout::GitlabLayout;
use factory_simulator::http_api::simulator_router::simulator_router;
use factory_simulator::http_api::simulator_state::SimulatorState;
use factory_simulator::rules::advance_world::advance_world;
use factory_simulator::rules::starting_world::starting_size::StartingSize;
use factory_simulator::rules::starting_world::{WorldStart, starting_world};

const STORED_ISSUE_COUNT: usize = 300;
/// How many issues the client asks for at a time.
const ISSUE_COUNT_PER_PAGE: usize = 100;

/// The simulator of the repository's `factory.yaml`, started an hour ago and served, with a client reading it.
struct ServedSimulator {
    simulator_state: SimulatorState,
    gitlab_client: GitlabClient,
    floor_configuration: FloorConfiguration,
    started_at: DateTime<Utc>,
}

impl ServedSimulator {
    async fn start() -> Self {
        let floor_configuration_path: PathBuf =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../factory.yaml");
        let floor_configuration: FloorConfiguration =
            factory_host::factory_yaml_file::load_floor_configuration(&floor_configuration_path)
                .unwrap();
        let gitlab_layout: GitlabLayout = GitlabLayout::new(&floor_configuration).unwrap();
        let started_at: DateTime<Utc> = Utc::now() - Duration::hours(1);
        let world_start: WorldStart = WorldStart {
            starting_size: StartingSize {
                stored_issue_count: STORED_ISSUE_COUNT as u32,
                ..StartingSize::default()
            },
            seed: 1,
            started_at,
        };
        let world: World = starting_world(&gitlab_layout, &world_start);
        let simulator_state: SimulatorState = SimulatorState::new(world, gitlab_layout);
        let tcp_listener: TcpListener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let simulator_address: SocketAddr = tcp_listener.local_addr().unwrap();
        let router: Router = simulator_router(simulator_state.clone());
        tokio::spawn(axum::serve(tcp_listener, router).into_future());
        Self {
            simulator_state,
            gitlab_client: GitlabClient::new(&format!("http://{simulator_address}"), "any-token")
                .unwrap(),
            floor_configuration,
            started_at,
        }
    }

    fn issue_count(&self) -> usize {
        self.simulator_state.locked_world().issues.len()
    }

    async fn all_issues(&self) -> Vec<Issue> {
        self.issues_changed_since(None).await
    }

    /// An instant between the start and any advance.
    fn instant_after_start(&self) -> DateTime<Utc> {
        self.started_at + Duration::minutes(30)
    }

    async fn issues_changed_since(&self, updated_since: Option<DateTime<Utc>>) -> Vec<Issue> {
        let issues_to_read: Vec<IssuesToRead> = self
            .floor_configuration
            .gitlab
            .parts()
            .into_iter()
            .map(|gitlab_scope_part: GitlabScopePart| IssuesToRead {
                gitlab_scope_part,
                updated_since,
            })
            .collect();
        self.gitlab_client
            .changed_issues(&issues_to_read, &self.floor_configuration.feature_source)
            .await
            .unwrap()
    }

    async fn label_changes_of(&self, issue: &Issue) -> Vec<LabelChange> {
        self.gitlab_client
            .label_changes(&issue.work_item)
            .await
            .unwrap()
    }

    fn advance_twice(&self) {
        for _ in 0..2 {
            advance_world(
                &mut self.simulator_state.locked_world(),
                &self.simulator_state.gitlab_layout,
                Utc::now(),
            );
        }
    }
}

fn has_label(issue: &Issue, label: &str) -> bool {
    issue
        .work_item
        .labels
        .iter()
        .any(|own_label: &Label| own_label.as_str() == label)
}

#[tokio::test]
async fn every_issue_is_listed_once_over_several_pages() {
    let served_simulator: ServedSimulator = ServedSimulator::start().await;
    let mut issue_ids: Vec<i64> = served_simulator
        .all_issues()
        .await
        .iter()
        .map(|issue: &Issue| issue.work_item.id)
        .collect();
    assert!(issue_ids.len() > 4 * ISSUE_COUNT_PER_PAGE);
    assert_eq!(issue_ids.len(), served_simulator.issue_count());
    issue_ids.sort();
    issue_ids.dedup();
    assert_eq!(issue_ids.len(), served_simulator.issue_count());
}

#[tokio::test]
async fn closed_issues_are_listed_too() {
    let issues: Vec<Issue> = ServedSimulator::start().await.all_issues().await;
    assert!(
        issues
            .iter()
            .any(|issue: &Issue| issue.work_item.state == "closed")
    );
}

#[tokio::test]
async fn the_issues_in_the_storage_carry_its_label() {
    let issues: Vec<Issue> = ServedSimulator::start().await.all_issues().await;
    let stored_issue_count: usize = issues
        .iter()
        .filter(|issue: &&Issue| has_label(issue, "dev::backlog"))
        .count();
    assert_eq!(stored_issue_count, STORED_ISSUE_COUNT);
}

#[tokio::test]
async fn every_epic_holding_an_issue_is_among_the_open_epics() {
    let served_simulator: ServedSimulator = ServedSimulator::start().await;
    let open_epics: Vec<FeatureAtSource> = served_simulator
        .gitlab_client
        .open_epics(&served_simulator.floor_configuration.gitlab)
        .await
        .unwrap();
    let issues: Vec<Issue> = served_simulator.all_issues().await;
    let features_of_issues: Vec<&FeatureAtSource> = issues
        .iter()
        .flat_map(|issue: &Issue| &issue.features)
        .collect();
    assert!(!features_of_issues.is_empty());
    assert!(features_of_issues.iter().all(|feature: &&FeatureAtSource| {
        open_epics
            .iter()
            .any(|epic: &FeatureAtSource| epic.source_ref == feature.source_ref)
    }));
}

#[tokio::test]
async fn the_label_changes_of_an_issue_in_review_include_one_of_the_review_label() {
    let served_simulator: ServedSimulator = ServedSimulator::start().await;
    let issues: Vec<Issue> = served_simulator.all_issues().await;
    let issue_in_review: &Issue = issues
        .iter()
        .find(|issue: &&Issue| has_label(issue, "dev::review"))
        .unwrap();
    let label_changes: Vec<LabelChange> = served_simulator.label_changes_of(issue_in_review).await;
    assert!(
        label_changes
            .iter()
            .any(|label_change: &LabelChange| label_change.label == Label::from("dev::review"))
    );
}

#[tokio::test]
async fn some_issues_past_the_review_have_merge_requests() {
    let served_simulator: ServedSimulator = ServedSimulator::start().await;
    let mut merge_request_count: usize = 0;
    for issue in served_simulator.all_issues().await {
        if has_label(&issue, "dev::test") {
            merge_request_count += served_simulator
                .gitlab_client
                .related_merge_requests(&issue.work_item)
                .await
                .unwrap()
                .len();
        }
    }
    assert!(merge_request_count > 0);
}

#[tokio::test]
async fn no_issue_is_listed_as_changed_before_an_advance() {
    let served_simulator: ServedSimulator = ServedSimulator::start().await;
    let instant_after_start: DateTime<Utc> = served_simulator.instant_after_start();
    let changed_issues: Vec<Issue> = served_simulator
        .issues_changed_since(Some(instant_after_start))
        .await;
    assert!(changed_issues.is_empty());
}

#[tokio::test]
async fn two_advances_change_some_issues_but_not_all() {
    let served_simulator: ServedSimulator = ServedSimulator::start().await;
    served_simulator.advance_twice();
    let changed_issues: Vec<Issue> = served_simulator
        .issues_changed_since(Some(served_simulator.instant_after_start()))
        .await;
    assert!(!changed_issues.is_empty());
    assert!(changed_issues.len() < served_simulator.issue_count());
}

/// Closing an issue is not a label event: an issue may be listed as changed without a new label change.
#[tokio::test]
async fn a_changed_issue_has_a_new_label_change_or_is_closed() {
    let served_simulator: ServedSimulator = ServedSimulator::start().await;
    served_simulator.advance_twice();
    let instant_after_start: DateTime<Utc> = served_simulator.instant_after_start();
    let mut issue_count_with_new_label_change: i32 = 0;
    for issue in served_simulator
        .issues_changed_since(Some(instant_after_start))
        .await
    {
        let has_new_label_change: bool = served_simulator
            .label_changes_of(&issue)
            .await
            .iter()
            .any(|label_change: &LabelChange| label_change.changed_at >= instant_after_start);
        if has_new_label_change {
            issue_count_with_new_label_change += 1;
        } else {
            assert_eq!(issue.work_item.state, "closed", "{}", issue.work_item.title);
        }
    }
    assert!(issue_count_with_new_label_change > 0);
}
