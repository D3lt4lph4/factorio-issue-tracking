//! How GitLab is asked: the client, one request, the pages of a list and the parts of an address.

pub(crate) mod encoded_path;
mod error_with_causes;
mod fetch_pages;
pub(crate) mod gitlab_client;
mod send_request;
