use std::time::Duration;

#[derive(Debug)]
pub struct JobResult {
    pub id: u128,
    pub stdout: String,
    pub stderr: String,
    pub status: JobStatus,
    pub exit_code: Option<i32>,
    pub duration_ms: Duration,
}

#[derive(Debug)]
pub enum JobStatus {
    Pending,
    Running,
    Completed,
    Failed,
}
