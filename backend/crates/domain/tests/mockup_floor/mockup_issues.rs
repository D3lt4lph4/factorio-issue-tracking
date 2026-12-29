//! The open issues of the mock-up, line by line.

use crate::mockup_features::{BILLING_FEATURE_ID, ERP_FEATURE_ID, PORTAL_FEATURE_ID};

/// An open issue at a step of the mock-up.
pub struct MockupIssue {
    pub id: i64,
    pub title: &'static str,
    pub step_label: &'static str,
    /// Whole working days since it entered its step.
    pub days_in_step: u32,
    pub assignee: &'static str,
    pub feature_id: Option<&'static str>,
    pub mockup_merge_requests: Vec<MockupMergeRequest>,
}

/// A merge request of an issue, in the repository of that name.
pub struct MockupMergeRequest {
    pub repository: &'static str,
    pub reviewer: Option<&'static str>,
}

/// An issue at no step yet, assigned to nobody.
fn issue(id: i64, title: &'static str) -> MockupIssue {
    MockupIssue {
        id,
        title,
        step_label: "",
        days_in_step: 0,
        assignee: "",
        feature_id: None,
        mockup_merge_requests: vec![],
    }
}

impl MockupIssue {
    fn at_step(self, step_label: &'static str) -> Self {
        Self { step_label, ..self }
    }

    fn for_working_days(self, days_in_step: u32) -> Self {
        Self {
            days_in_step,
            ..self
        }
    }

    fn assigned_to(self, assignee: &'static str) -> Self {
        Self { assignee, ..self }
    }

    fn of_feature(self, feature_id: &'static str) -> Self {
        Self {
            feature_id: Some(feature_id),
            ..self
        }
    }

    /// Adds a merge request nobody reviews yet.
    fn with_merge_request_in(mut self, repository: &'static str) -> Self {
        self.mockup_merge_requests.push(MockupMergeRequest {
            repository,
            reviewer: None,
        });
        self
    }

    /// Gives the merge request added last its reviewer.
    fn reviewed_by(mut self, reviewer: &'static str) -> Self {
        let last_mockup_merge_request: Option<&mut MockupMergeRequest> =
            self.mockup_merge_requests.last_mut();
        last_mockup_merge_request.unwrap().reviewer = Some(reviewer);
        self
    }
}

/// Every open issue, in the order of the lines and of their steps.
pub fn mockup_issues() -> Vec<MockupIssue> {
    [
        functional_requirements(),
        technical_requirements(),
        client_bugs(),
        developments_before_review(),
        developments_in_review(),
        developments_in_test(),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// The issues of the line "Functional requirements".
fn functional_requirements() -> Vec<MockupIssue> {
    vec![
        issue(305, "Scope of the billing connector")
            .at_step("functional::draft")
            .for_working_days(2)
            .assigned_to("CM")
            .of_feature(BILLING_FEATURE_ID),
        issue(298, "Single sign-on for the client portal")
            .at_step("functional::draft")
            .for_working_days(4)
            .assigned_to("CM")
            .of_feature(PORTAL_FEATURE_ID),
        issue(301, "Stock levels sync, both directions")
            .at_step("functional::validation")
            .for_working_days(2)
            .assigned_to("AK")
            .of_feature(ERP_FEATURE_ID),
    ]
}

/// The issues of the line "Technical requirements".
fn technical_requirements() -> Vec<MockupIssue> {
    vec![
        issue(294, "Order status push to the ERP")
            .at_step("technical::draft")
            .for_working_days(6)
            .assigned_to("JD")
            .of_feature(ERP_FEATURE_ID),
        issue(292, "Retry policy for failed syncs")
            .at_step("technical::draft")
            .for_working_days(3)
            .assigned_to("JD")
            .of_feature(ERP_FEATURE_ID),
        issue(290, "Product catalogue import")
            .at_step("technical::validation")
            .for_working_days(7)
            .assigned_to("SB")
            .of_feature(BILLING_FEATURE_ID),
        issue(288, "Audit log export")
            .at_step("technical::validation")
            .for_working_days(5)
            .assigned_to("AK")
            .of_feature(PORTAL_FEATURE_ID),
        issue(286, "Webhook payload format")
            .at_step("technical::validation")
            .for_working_days(4)
            .assigned_to("SB")
            .of_feature(BILLING_FEATURE_ID),
    ]
}

/// The issues of the line "Client bugs".
fn client_bugs() -> Vec<MockupIssue> {
    vec![
        issue(409, "Sync stops at midnight")
            .at_step("support::reproducing")
            .for_working_days(1)
            .assigned_to("LM"),
    ]
}

/// The issues of the line "Development" at its first step.
fn developments_before_review() -> Vec<MockupIssue> {
    vec![
        issue(214, "Token refresh for the CRM connector")
            .at_step("dev::doing")
            .for_working_days(3)
            .assigned_to("AK")
            .of_feature(BILLING_FEATURE_ID),
        issue(219, "Batch import of contacts")
            .at_step("dev::doing")
            .for_working_days(11)
            .assigned_to("SB")
            .of_feature(BILLING_FEATURE_ID),
        issue(222, "Pagination in the orders API")
            .at_step("dev::doing")
            .for_working_days(1)
            .assigned_to("LM")
            .of_feature(ERP_FEATURE_ID),
        issue(225, "Settings screen for connectors")
            .at_step("dev::doing")
            .for_working_days(5)
            .assigned_to("JD")
            .of_feature(PORTAL_FEATURE_ID),
        issue(231, "SFTP connector: retry on timeout")
            .at_step("dev::doing")
            .for_working_days(2)
            .assigned_to("LM")
            .of_feature(ERP_FEATURE_ID),
        issue(236, "Export mapping for invoices")
            .at_step("dev::doing")
            .for_working_days(9)
            .assigned_to("SB")
            .of_feature(BILLING_FEATURE_ID),
    ]
}

/// The issues of the line "Development" in review, with their merge requests.
fn developments_in_review() -> Vec<MockupIssue> {
    vec![
        issue(207, "Webhook signature check")
            .at_step("dev::review")
            .for_working_days(6)
            .assigned_to("JD")
            .of_feature(BILLING_FEATURE_ID)
            .with_merge_request_in("api")
            .reviewed_by("AK")
            .with_merge_request_in("connectors"),
        issue(211, "Rate limit handling")
            .at_step("dev::review")
            .for_working_days(1)
            .assigned_to("AK")
            .of_feature(ERP_FEATURE_ID)
            .with_merge_request_in("api")
            .reviewed_by("JD"),
        issue(203, "Field mapping editor")
            .at_step("dev::review")
            .for_working_days(5)
            .assigned_to("CM")
            .of_feature(PORTAL_FEATURE_ID)
            .with_merge_request_in("web")
            .reviewed_by("LM"),
        issue(205, "Import log screen")
            .at_step("dev::review")
            .for_working_days(4)
            .assigned_to("SB")
            .of_feature(PORTAL_FEATURE_ID)
            .with_merge_request_in("web"),
        issue(209, "Timezone handling in exports")
            .at_step("dev::review")
            .for_working_days(3)
            .assigned_to("LM")
            .of_feature(ERP_FEATURE_ID)
            .with_merge_request_in("api")
            .reviewed_by("CM")
            .with_merge_request_in("web")
            .reviewed_by("CM"),
        issue(212, "Health check endpoint")
            .at_step("dev::review")
            .for_working_days(2)
            .assigned_to("AK")
            .of_feature(ERP_FEATURE_ID)
            .with_merge_request_in("api")
            .reviewed_by("SB"),
        issue(213, "Paging of sync history")
            .at_step("dev::review")
            .for_working_days(2)
            .assigned_to("JD")
            .of_feature(PORTAL_FEATURE_ID),
    ]
}

/// The issues of the line "Development" in test.
fn developments_in_test() -> Vec<MockupIssue> {
    vec![
        issue(198, "CSV delimiter detection")
            .at_step("dev::test")
            .for_working_days(2)
            .assigned_to("SB")
            .of_feature(BILLING_FEATURE_ID),
    ]
}
