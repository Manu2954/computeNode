use crate::job::{Job, JobExecution, JobResult, JobStatus};

#[derive(Debug)]
pub enum JobStoreError {
    DatabaseError(String),
}

pub trait JobStore {
    fn create_job(&self, new_job: &Job) -> Result<(), JobStoreError>;
    fn update_job_status(&self, job_id: &u128, status: &JobStatus) -> Result<(), JobStoreError>;
    fn update_job_current_attempt(
        &self,
        job_id: &u128,
        attempt_num: &i32,
    ) -> Result<(), JobStoreError>;
    fn update_job_status_current_attempt(
        &self,
        job_id: &u128,
        status: &JobStatus,
        attempt_num: &i32,
    ) -> Result<(), JobStoreError>;
    fn update_job_retry(&self, job_id: &u128, is_retry_safe: &bool) -> Result<(), JobStoreError>;
    fn get_job_by_id(&self, job_id: &u128) -> Result<Option<Job>, JobStoreError>;

    fn create_job_execution(&self, new_job_exe: &JobExecution) -> Result<(), JobStoreError>;
    fn update_job_execution(
        &self,
        job_exe_id: &u128,
        job_result: &JobResult,
    ) -> Result<(), JobStoreError>;
    fn get_job_execution_by_id(
        &self,
        job_exe_id: &u128,
    ) -> Result<Option<JobExecution>, JobStoreError>;
    fn get_job_executions(&self, job_id: &u128) -> Result<Vec<JobExecution>, JobStoreError>;
}

#[derive(Debug)]
pub struct PostgresJobStore {
    pool: sqlx::PgPool,
}

impl PostgresJobStore {
    // &str is a lightweight pointer to the actual string bytes + len, doesn't need stack frame entry
    pub async fn new(db_url: &str) -> Result<Self, sqlx::Error> {
        let pool = sqlx::postgres::PgPoolOptions::new().connect(db_url).await?;
        return Ok(PostgresJobStore { pool });
    }
}
