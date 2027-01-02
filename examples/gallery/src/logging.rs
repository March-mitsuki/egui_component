use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::{EnvFilter, Layer as _, layer::SubscriberExt, util::SubscriberInitExt};

pub struct LoggerGuard {
    _guard: WorkerGuard,
}

pub fn init_logging() -> LoggerGuard {
    let (stderr_nb, stderr_nb_guard) = tracing_appender::non_blocking(std::io::stderr());
    let filter = EnvFilter::from_default_env();
    // The performance report prints without `RUST_LOG` too.
    #[cfg(feature = "profiling")]
    let filter = filter.add_directive(
        format!("{}=info", crate::performance::LOG_TARGET)
            .parse()
            .expect("a valid log filter"),
    );
    // The filter is the log's alone, so it does not hide the spans that are measured.
    let log = tracing_subscriber::fmt::layer()
        .with_writer(stderr_nb)
        .with_ansi(true)
        .with_filter(filter);
    let registry = tracing_subscriber::registry().with(log);
    #[cfg(feature = "profiling")]
    let registry = registry.with(crate::performance::layer());
    registry.init();

    LoggerGuard {
        _guard: stderr_nb_guard,
    }
}
