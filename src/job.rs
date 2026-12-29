use std::time::Duration;
use uuid::Uuid;

#[derive(Debug)]
pub struct Job {
    pub job_id: Uuid,
    pub runtime: String,
    pub script_path: String,
    pub cpu_limit: u128,
    pub memory_limit: u128,
    pub timeout: u128,
    pub is_retry_safe: bool,
    pub created_at: i64,
    pub last_changed_at: i64,
    pub current_attempt: i32,
}

#[derive(Debug)]
pub struct JobExecution {
    pub job_execution_id: Uuid,
    pub job_id: u128,
    pub attempt_num: i32,
    pub status: JobStatus,
    pub start_timestamp: Option<i64>,
    pub end_timestamp: Option<i64>,
    pub duration: Option<Duration>,
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub failure_reason: Option<String>,
}

#[derive(Debug)]
pub struct JobResult {
    pub id: u128,
    pub stdout: String,
    pub stderr: String,
    pub status: JobStatus,
    pub exit_code: Option<i32>,
    pub duration: Duration,
}

#[derive(Debug)]
pub enum JobStatus {
    Pending,
    Running,
    Completed,
    Failed,
}
