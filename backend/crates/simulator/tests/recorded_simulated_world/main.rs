//! What the simulator answers for seed 1 at a fixed instant, at the start and after 20 advances, compared with recorded
//! files. One draw of the random generator added, removed or moved changes every world built after it: this sees it.

#[path = "../../../domain/tests/recorded/recorded_text.rs"]
mod recorded_text;
mod router_answer;

use factory_domain::computed::floor_plan::FloorConfiguration;
use factory_simulator::world::World;
use serde_json::Value;
use std::fmt::Write;
use std::net::SocketAddr;
use std::path::Path;

use chrono::{DateTime, Duration, TimeZone, Utc};
use factory_simulator::gitlab_layout::GitlabLayout;
use factory_simulator::http_api::simulator_state::SimulatorState;
use factory_simulator::rules::advance_world::advance_world;
use factory_simulator::rules::starting_world::starting_size::StartingSize;
use factory_simulator::rules::starting_world::{WorldStart, starting_world};

use crate::recorded_text::assert_matches_recorded_file;
use crate::router_answer::{RouterAnswer, serve_on_free_port};

const ADVANCE_COUNT: i32 = 20;

#[tokio::test(flavor = "multi_thread")]
async fn the_world_of_the_repository_floor_configuration_is_the_recorded_one() {
    assert_world_is_recorded(RecordedWorld {
        floor_configuration_path: "../../../factory.yaml",
        recorded_path: "tests/recorded/repository_floor_world.txt",
    })
    .await;
}

#[tokio::test(flavor = "multi_thread")]
async fn the_world_of_a_floor_configuration_with_label_prefix_features_is_the_recorded_one() {
    assert_world_is_recorded(RecordedWorld {
        floor_configuration_path: "tests/recorded_simulated_world/label_prefix_floor_configuration.yaml",
        recorded_path: "tests/recorded/label_prefix_floor_world.txt",
    })
    .await;
}

#[tokio::test(flavor = "multi_thread")]
async fn the_status_with_the_ids_answered_to_each_path_is_the_recorded_one() {
    let crate_folder: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    let floor_configuration: FloorConfiguration =
        factory_host::factory_yaml_file::load_floor_configuration(
            &crate_folder.join("../../../factory.yaml"),
        )
        .unwrap();
    let gitlab_layout: GitlabLayout = GitlabLayout::new(&floor_configuration).unwrap();
    let world: World = starting_world(&gitlab_layout, &small_world_start());
    let simulator_address: SocketAddr =
        serve_on_free_port(SimulatorState::new(world, gitlab_layout)).await;

    let answers_text: String = tokio::task::spawn_blocking(move || {
        ASKED_PATHS
            .map(|path: &str| write_answer_in_short(simulator_address, path))
            .concat()
    })
    .await
    .unwrap();

    assert_matches_recorded_file(
        &crate_folder.join("tests/recorded/answers_in_short.txt"),
        &answers_text,
    );
}

const ASKED_PATHS: [&str; 17] = [
    "/api/v4/groups/example-group/issues",
    "/api/v4/groups/example-group/issues?page=4",
    "/api/v4/groups/example-group/issues?page=5",
    "/api/v4/groups/example-group/issues?page=abc&per_page=0",
    "/api/v4/groups/example-group/issues?per_page=1000",
    "/api/v4/groups/example-group/issues?state=opened&per_page=100",
    "/api/v4/groups/example-group/issues?state=closed&per_page=100",
    "/api/v4/groups/example-group/issues?state=other&per_page=1",
    "/api/v4/groups/example-group/issues?updated_after=2026-12-09T00:00:00Z",
    "/api/v4/groups/example-group/issues?updated_after=yesterday",
    "/api/v4/groups/other/issues",
    "/api/v4/groups/other/epics",
    "/api/v4/groups/example-group/epics?per_page=3",
    "/api/v4/projects/example-group%2Fdevelopment/issues?per_page=3",
    "/api/v4/projects/example-group%2Fother/issues",
    "/api/v4/projects/example-group%2Fdevelopment/issues/9999/resource_label_events",
    "/api/v4/projects/example-group%2Fdevelopment/issues/9999/related_merge_requests",
];

/// The status, then the ids and the page headers of a list, or the text of a refusal.
fn write_answer_in_short(simulator_address: SocketAddr, path: &str) -> String {
    let router_answer: RouterAnswer = RouterAnswer::get(simulator_address, path);
    let status_line: &str = router_answer.status_line();
    if status_line != "HTTP/1.1 200 OK" {
        return format!("{path}\n  {status_line} {}\n", router_answer.body);
    }
    let listed_ids: Vec<String> = router_answer
        .listed_json()
        .iter()
        .map(|listed_json: &Value| listed_json["id"].to_string())
        .collect();
    format!(
        "{path}\n  {status_line}, x-total {}, x-next-page {:?}, ids {}\n",
        router_answer.header("x-total"),
        router_answer.header("x-next-page"),
        listed_ids.join(" ")
    )
}

/// The file recorded for the world of a floor configuration; both paths are relative to the crate.
struct RecordedWorld {
    floor_configuration_path: &'static str,
    recorded_path: &'static str,
}

async fn assert_world_is_recorded(recorded_world: RecordedWorld) {
    let crate_folder: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    let floor_configuration: FloorConfiguration =
        factory_host::factory_yaml_file::load_floor_configuration(
            &crate_folder.join(recorded_world.floor_configuration_path),
        )
        .unwrap();
    let gitlab_layout: GitlabLayout = GitlabLayout::new(&floor_configuration).unwrap();
    let world: World = starting_world(&gitlab_layout, &small_world_start());
    let simulator_state: SimulatorState = SimulatorState::new(world, gitlab_layout);
    let simulator_address: SocketAddr = serve_on_free_port(simulator_state.clone()).await;

    let mut world_text: String = String::from("AT THE START\n");
    world_text += &all_answers(simulator_address).await;
    for advance_number in 1..=ADVANCE_COUNT {
        advance_world(
            &mut simulator_state.locked_world(),
            &simulator_state.gitlab_layout,
            started_at() + Duration::hours(advance_number.into()),
        );
    }
    writeln!(world_text, "\nAFTER {ADVANCE_COUNT} ADVANCES").unwrap();
    world_text += &all_answers(simulator_address).await;

    assert_matches_recorded_file(
        &crate_folder.join(recorded_world.recorded_path),
        &world_text,
    );
}

fn started_at() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 10, 12, 0, 0).unwrap()
}

/// Enough for every rule to apply, few enough for the recorded file to be read.
fn small_world_start() -> WorldStart {
    WorldStart {
        starting_size: StartingSize {
            open_issue_count_per_feeding_line: 10,
            stored_issue_count: 12,
            closed_issue_count_per_line: 3,
            feature_count: 4,
            history_days: 60,
        },
        seed: 1,
        started_at: started_at(),
    }
}

async fn all_answers(simulator_address: SocketAddr) -> String {
    tokio::task::spawn_blocking(move || write_all_answers(simulator_address))
        .await
        .unwrap()
}

/// The summary, the epics, then each issue followed by its label events and its merge requests, one per line.
fn write_all_answers(simulator_address: SocketAddr) -> String {
    let mut answers_text: String = String::new();
    let summary_answer: RouterAnswer = RouterAnswer::get(simulator_address, "/simulator");
    writeln!(answers_text, "{}", summary_answer.body).unwrap();
    write_list(
        &mut answers_text,
        simulator_address,
        "/api/v4/groups/example-group/epics",
    );
    let mut page_number: i32 = 1;
    loop {
        let issues_path: String = format!(
            "/api/v4/groups/example-group/issues?state=all&per_page=100&page={page_number}"
        );
        let issues_answer: RouterAnswer = RouterAnswer::get(simulator_address, &issues_path);
        writeln!(
            answers_text,
            "{issues_path}: {} issues",
            issues_answer.header("x-total")
        )
        .unwrap();
        for issue_json in issues_answer.listed_json() {
            writeln!(answers_text, "{issue_json}").unwrap();
            let project_path: String = issue_json["references"]["full"]
                .as_str()
                .unwrap()
                .split('#')
                .next()
                .unwrap()
                .replace('/', "%2F");
            let issue_path: String = format!(
                "/api/v4/projects/{project_path}/issues/{}",
                issue_json["iid"]
            );
            write_list(
                &mut answers_text,
                simulator_address,
                &format!("{issue_path}/resource_label_events?per_page=100"),
            );
            write_list(
                &mut answers_text,
                simulator_address,
                &format!("{issue_path}/related_merge_requests"),
            );
        }
        if issues_answer.header("x-next-page").is_empty() {
            return answers_text;
        }
        page_number += 1;
    }
}

fn write_list(answers_text: &mut String, simulator_address: SocketAddr, path: &str) {
    for listed_json in RouterAnswer::get(simulator_address, path).listed_json() {
        writeln!(answers_text, "  {listed_json}").unwrap();
    }
}
