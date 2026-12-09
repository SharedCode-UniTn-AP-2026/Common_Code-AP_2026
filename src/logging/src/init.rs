use std::error::Error;

use tracing::Subscriber;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::fmt::MakeWriter;
use tracing_subscriber::fmt::format::FmtSpan;
use tracing_subscriber::util::SubscriberInitExt;

/// Reason why [`init`] failed.
pub type InitError = Box<dyn Error + Send + Sync>;

/// Builds the subscriber without installing it, so that tests can use it.
pub(crate) fn build<W>(filter: EnvFilter, writer: W) -> impl Subscriber + Send + Sync
where
    W: for<'a> MakeWriter<'a> + Send + Sync + 'static,
{
    tracing_subscriber::fmt()
        .json()
        .with_env_filter(filter)
        .with_span_events(FmtSpan::CLOSE)
        .with_writer(writer)
        .finish()
}

/// Installs the global subscriber, which writes JSON lines to `writer`.
///
/// The filter is read from `RUST_LOG`; `default_filter` is used when that
/// variable is missing or invalid. Only the final binary should call this,
/// once, before spawning any thread.
///
/// # Errors
///
/// Returns an error if `default_filter` is needed and invalid, or if a global
/// subscriber is already installed.
pub fn init_with<W>(default_filter: &str, writer: W) -> Result<(), InitError>
where
    W: for<'a> MakeWriter<'a> + Send + Sync + 'static,
{
    let filter = EnvFilter::try_from_default_env().or_else(|_| EnvFilter::try_new(default_filter))?;
    build(filter, writer).try_init()?;
    Ok(())
}

/// Like [`init_with`], writing on `stderr`.
///
/// # Errors
///
/// Same as [`init_with`].
pub fn init(default_filter: &str) -> Result<(), InitError> {
    init_with(default_filter, std::io::stderr)
}
