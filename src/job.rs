use std::time::Duration;
use uuid::Uuid;

#[derive(Debug, sqlx::FromRow)]
pub struct Job {
    pub job_id: Uuid,
    pub runtime: String,
    pub script_path: String,
    pub cpu_limit: i64,
    pub memory_limit: i64,
    pub timeout: i64,
    pub is_retry_safe: bool,
    pub created_at: i64,
    pub last_changed_at: i64,
    pub current_attempt: i32,
}

#[derive(Debug, sqlx::FromRow)]
pub struct JobExecution {
    pub job_execution_id: Uuid,
    pub job_id: Uuid,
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

impl JobStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            JobStatus::Pending => "pending",
            JobStatus::Running => "running",
            JobStatus::Completed => "completed",
            JobStatus::Failed => "failed",
        }
    }
}
