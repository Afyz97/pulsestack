use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Monitoring {
    /// How many probes may be in flight at once, per scheduler process.
    #[env("MONITOR_CONCURRENCY", default = 20)]
    pub concurrency: usize,

    /// How many days of individual check results to keep.
    #[env("MONITOR_RETENTION_DAYS", default = 30)]
    pub retention_days: i64,
}
