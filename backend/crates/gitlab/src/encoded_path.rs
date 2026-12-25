/// A project or group path as one URL segment: slashes become `%2F`.
pub(crate) fn encoded_path(path: &str) -> String {
    path.replace('/', "%2F")
}
