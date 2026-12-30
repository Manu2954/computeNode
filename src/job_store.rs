use crate::job::{self, Job, JobExecution, JobResult, JobStatus};

#[derive(Debug)]
pub enum JobStoreError {
    DatabaseError(String),
}

pub trait JobStore {
    async fn create_job(&self, new_job: &Job) -> Result<(), JobStoreError>;
    // fn update_job_status(&self, job_id: &u128, status: &JobStatus) -> Result<(), JobStoreError>;
    // fn update_job_current_attempt(
    //     &self,
    //     job_id: &u128,
    //     attempt_num: &i32,
    // ) -> Result<(), JobStoreError>;
    // fn update_job_status_current_attempt(
    //     &self,
    //     job_id: &u128,
    //     status: &JobStatus,
    //     attempt_num: &i32,
    // ) -> Result<(), JobStoreError>;
    // fn update_job_retry(&self, job_id: &u128, is_retry_safe: &bool) -> Result<(), JobStoreError>;
    // fn get_job_by_id(&self, job_id: &u128) -> Result<Option<Job>, JobStoreError>;

    // fn create_job_execution(&self, new_job_exe: &JobExecution) -> Result<(), JobStoreError>;
    // fn update_job_execution(
    //     &self,
    //     job_exe_id: &u128,
    //     job_result: &JobResult,
    // ) -> Result<(), JobStoreError>;
    // fn get_job_execution_by_id(
    //     &self,
    //     job_exe_id: &u128,
    // ) -> Result<Option<JobExecution>, JobStoreError>;
    // fn get_job_executions(&self, job_id: &u128) -> Result<Vec<JobExecution>, JobStoreError>;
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

impl JobStore for PostgresJobStore {
    async fn create_job(&self, new_job: &Job) -> Result<(), JobStoreError> {
        sqlx::query(
            "INSERT INTO jobs (
                job_id,
                runtime,
                script_path,
                cpu_limit_millicores,
                memory_limit_bytes,
                timeout_ms,
                is_retry_safe,
                created_at,
                last_changed_at,
                current_attempt
            ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
        )
        .bind(new_job.job_id)
        .bind(&new_job.runtime)
        .bind(&new_job.script_path)
        .bind(new_job.cpu_limit)
        .bind(new_job.memory_limit)
        .bind(new_job.timeout)
        .bind(new_job.is_retry_safe)
        .bind(new_job.created_at)
        .bind(new_job.last_changed_at)
        .bind(new_job.current_attempt)
        .execute(&self.pool)
        .await
        .map_err(|e| JobStoreError::DatabaseError(e.to_string()))?;

        Ok(())
    }
}
