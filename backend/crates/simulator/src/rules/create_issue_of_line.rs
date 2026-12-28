use chrono::{DateTime, Utc};
use factory_domain::computed::floor_plan::feature_source_plan::FeatureSourcePlan;
use factory_domain::label::Label;

use crate::gitlab_layout::GitlabLayout;
use crate::world::World;
use crate::world::create_issue::NewIssue;
use crate::world::issue_title::new_title;
use crate::world::random_username::random_username;

/// An issue about to be created in the project of a line.
pub struct NewIssueOfLine {
    pub line_index: usize,
    /// Index into the world's features.
    pub feature_index: Option<usize>,
    pub is_assigned: bool,
    pub created_at: DateTime<Utc>,
}

/// Creates the issue with a made-up title and deadline, and returns its id. It carries the main label of the line
/// and none of its other labels yet; when features are told by a label prefix, it also carries the label of its feature.
pub fn create_issue_of_line(
    world: &mut World,
    gitlab_layout: &GitlabLayout,
    new_issue_of_line: &NewIssueOfLine,
) -> i64 {
    let &NewIssueOfLine {
        line_index,
        feature_index,
        is_assigned,
        created_at,
    }: &NewIssueOfLine = new_issue_of_line;
    let title: String = new_title(world, gitlab_layout);
    let assignees: Vec<String> = if is_assigned {
        vec![random_username(&mut world.random)]
    } else {
        Vec::new()
    };
    let issue_id: i64 = world.create_issue(NewIssue {
        project_path: gitlab_layout.simulated_lines[line_index]
            .project_path
            .clone(),
        title,
        assignees,
        feature_index,
        created_at,
    });
    world.give_issue_deadline(issue_id, created_at);
    world.add_label(
        issue_id,
        &gitlab_layout.line_at(line_index).main_label,
        created_at,
    );
    if let (Some(feature_index), FeatureSourcePlan::LabelPrefix { label_prefix }) =
        (feature_index, &gitlab_layout.feature_source)
    {
        let feature_label: Label = Label::from(format!(
            "{label_prefix}{}",
            world.features[feature_index].title
        ));
        world.add_label(issue_id, &feature_label, created_at);
    }
    issue_id
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::{
        FUNCTIONAL_LINE_INDEX, empty_world, example_layout,
        example_layout_with_label_prefix_features, example_now,
    };
    use crate::world::feature::Feature;
    use crate::world::issue::Issue;

    const FEATURE_ID: i64 = 5000;

    /// An issue created in the only feature of the world.
    fn issue_created_in_feature(gitlab_layout: &GitlabLayout, feature_title: &str) -> Issue {
        let mut world: World = empty_world();
        let feature_index: usize = world.features.len();
        world.features.push(Feature {
            id: FEATURE_ID,
            title: feature_title.to_string(),
        });
        let issue_id: i64 = create_issue_of_line(
            &mut world,
            gitlab_layout,
            &NewIssueOfLine {
                line_index: FUNCTIONAL_LINE_INDEX,
                feature_index: Some(feature_index),
                is_assigned: false,
                created_at: example_now(),
            },
        );
        world.issue(issue_id).clone()
    }

    #[test]
    fn with_features_told_by_label_an_issue_carries_the_label_of_its_feature() {
        let issue: Issue = issue_created_in_feature(
            &example_layout_with_label_prefix_features(),
            "Invoice export",
        );
        assert_eq!(
            issue.labels,
            [
                Label::from("cat::functional"),
                Label::from("feature::Invoice export")
            ]
        );
    }

    #[test]
    fn with_features_told_by_epic_an_issue_carries_only_the_main_label_of_its_line() {
        let issue: Issue = issue_created_in_feature(&example_layout(), "Invoice export");
        assert_eq!(issue.labels, [Label::from("cat::functional")]);
    }
}
