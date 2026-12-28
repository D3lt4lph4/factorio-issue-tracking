use std::error::Error;

/// The error followed by every cause behind it. `reqwest` says only "error sending request" at the top: that the
/// connection was refused, or which field of an answer did not match, is in the causes.
pub(crate) fn error_with_causes(error: &dyn Error) -> String {
    let mut text: String = error.to_string();
    let mut cause: Option<&dyn Error> = error.source();
    while let Some(error) = cause {
        text.push_str(": ");
        text.push_str(&error.to_string());
        cause = error.source();
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn the_cause_of_a_refused_connection_is_told() {
        // Nothing listens on port 1.
        let unanswered_url: &str = "http://127.0.0.1:1/";
        let error: reqwest::Error = reqwest::get(unanswered_url).await.unwrap_err();
        let text: String = error_with_causes(&error);
        assert!(text.starts_with(&error.to_string()));
        assert!(text.contains("tcp connect error"), "{text}");
    }
}
