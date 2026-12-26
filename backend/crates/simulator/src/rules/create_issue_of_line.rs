use chrono::{DateTime, Utc};
use factory_domain::feature_source::FeatureSource;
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

/// Creates the issue with a made-up title and deadline, and returns its id. It carries no label of the line yet; when
/// features are told by a label prefix, it carries the label of its feature.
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
    if let (Some(feature_index), FeatureSource::LabelPrefix { prefix }) =
        (feature_index, &gitlab_layout.feature_source)
    {
        let feature_label: Label =
            Label::from(format!("{prefix}{}", world.features[feature_index].title));
        world.add_label(issue_id, &feature_label, created_at);
    }
    issue_id
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::{
        FUNCTIONAL_LINE_INDEX, example_layout, example_layout_with_label_prefix_features,
        example_now,
    };
    use crate::world::feature::Feature;
    use crate::world::issue::Issue;

    fn issue_created_in_invoice_export(gitlab_layout: &GitlabLayout) -> Issue {
        let mut world: World = World::new(1);
        world.features.push(Feature {
            id: 5000,
            title: "Invoice export".to_string(),
        });
        let issue_id: i64 = create_issue_of_line(
            &mut world,
            gitlab_layout,
            &NewIssueOfLine {
                line_index: FUNCTIONAL_LINE_INDEX,
                feature_index: Some(0),
                is_assigned: false,
                created_at: example_now(),
            },
        );
        world.issue(issue_id).clone()
    }

    #[test]
    fn with_features_told_by_label_an_issue_carries_the_label_of_its_feature() {
        let issue: Issue =
            issue_created_in_invoice_export(&example_layout_with_label_prefix_features());
        assert_eq!(issue.labels, [Label::from("feature::Invoice export")]);
    }

    #[test]
    fn with_features_told_by_epic_an_issue_carries_no_label_for_its_feature() {
        let issue: Issue = issue_created_in_invoice_export(&example_layout());
        assert!(issue.labels.is_empty());
    }
}
