use tracing::level_filters::LevelFilter;
use tracing_subscriber::filter::Targets;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

/// Starts the server log: one line per event on the standard error, with its time (UTC), level and module.
/// The crates of the issue factory write from `INFO` up; the libraries only their warnings and errors.
pub fn start_server_log() {
    let log_level_targets: Targets = Targets::new()
        .with_default(LevelFilter::WARN)
        // Every crate name of the workspace starts so.
        .with_target("factory", LevelFilter::INFO);
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::fmt::layer()
                .with_writer(std::io::stderr)
                .with_ansi(false),
        )
        .with(log_level_targets)
        .init();
}
