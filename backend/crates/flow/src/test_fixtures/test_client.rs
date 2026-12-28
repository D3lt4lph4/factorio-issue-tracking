use factory_domain::aggregates::floor_configuration::client::Client;
use factory_domain::label::Label;

/// A client named after its key, told by no label nor project yet.
pub fn client(key: &str) -> Client {
    Client {
        key: key.to_string(),
        name: key.to_string(),
        label: None,
        projects: vec![],
    }
}

pub trait ClientBuilder {
    fn told_by_label(self, label: &str) -> Self;
    fn told_by_project(self, project_path: &str) -> Self;
}

impl ClientBuilder for Client {
    fn told_by_label(mut self, label: &str) -> Self {
        self.label = Some(Label::from(label));
        self
    }

    fn told_by_project(mut self, project_path: &str) -> Self {
        self.projects.push(project_path.to_string());
        self
    }
}
