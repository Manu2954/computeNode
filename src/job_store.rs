use uuid::Uuid;

use crate::job::{Job, JobExecution};

#[derive(Debug)]
pub enum JobStoreError {
    DatabaseError(String),
}

#[derive(Debug, sqlx::FromRow)]
struct JobExecutionRow {
    job_execution_id: Uuid,
    job_id: Uuid,
    attempt_num: i32,
    status: String,
    start_timestamp: Option<i64>,
    end_timestamp: Option<i64>,
    duration_ms: Option<i64>,
    exit_code: Option<i32>,
    stdout: String,
    stderr: String,
    failure_reason: Option<String>,
}

impl TryFrom<JobExecutionRow> for JobExecution {
    type Error = JobStoreError;

    fn try_from(row: JobExecutionRow) -> Result<Self, Self::Error> {
        let status = JobStatus::from_str(&row.status).map_err(JobStoreError::DatabaseError)?;

        let duration = row
            .duration_ms
            .map(|ms| {
                u64::try_from(ms)
                    .map(Duration::from_millis)
                    .map_err(|e| JobStoreError::DatabaseError(e.to_string()))
            })
            .transpose()?;

        Ok(JobExecution {
            job_execution_id: row.job_execution_id,
            job_id: row.job_id,
            attempt_num: row.attempt_num,
            status,
            start_timestamp: row.start_timestamp,
            end_timestamp: row.end_timestamp,
            duration,
            exit_code: row.exit_code,
            stdout: row.stdout,
            stderr: row.stderr,
            failure_reason: row.failure_reason,
        })
    }
}

pub trait JobStore {
    async fn create_job(&self, new_job: &Job) -> Result<(), JobStoreError>;
    // async fn update_job_status(
    //     &self,
    //     job_id: &u128,
    //     status: &JobStatus,
    // ) -> Result<(), JobStoreError>;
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
    async fn get_job_by_id(&self, job_id: &Uuid) -> Result<Option<Job>, JobStoreError>;

    async fn create_job_execution(&self, new_job_exe: &JobExecution) -> Result<(), JobStoreError>;
    async fn update_job_execution(&self, job_execution: &JobExecution)
    -> Result<(), JobStoreError>;
    // fn get_job_execution_by_id(
    //     &self,
    //     job_exe_id: &u128,
    // ) -> Result<Option<JobExecution>, JobStoreError>;
    async fn get_job_executions(&self, job_id: &Uuid) -> Result<Vec<JobExecution>, JobStoreError>;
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

    async fn get_job_by_id(&self, job_id: &Uuid) -> Result<Option<Job>, JobStoreError> {
        let job = sqlx::query_as::<_, Job>(
            r#"
            SELECT
            job_id,
                runtime,
                script_path,
                cpu_limit_millicores AS cpu_limit,
                memory_limit_bytes AS memory_limit,
                timeout_ms AS timeout,
                is_retry_safe,
                created_at,
                last_changed_at,
                current_attempt
            FROM jobs WHERE job_id = $1
            "#,
        )
        .bind(job_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| JobStoreError::DatabaseError(e.to_string()))?;

        Ok(job)
    }

    async fn create_job_execution(&self, new_job_exe: &JobExecution) -> Result<(), JobStoreError> {
        let duration_ms = new_job_exe
            .duration
            .map(|d| i64::try_from(d.as_millis()))
            .transpose()
            .map_err(|e| JobStoreError::DatabaseError(e.to_string()))?;

        sqlx::query(
            r#"
            INSERT INTO job_executions(
            job_execution_id,
            job_id,
            attempt_num,
            status,
            start_timestamp,
            end_timestamp,
            duration_ms,
            exit_code,
            stdout,
            stderr,
            failure_reason
            ) VALUES($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
            "#,
        )
        .bind(new_job_exe.job_execution_id)
        .bind(new_job_exe.job_id)
        .bind(new_job_exe.attempt_num)
        .bind(new_job_exe.status.as_str())
        .bind(new_job_exe.start_timestamp)
        .bind(new_job_exe.end_timestamp)
        .bind(duration_ms)
        .bind(new_job_exe.exit_code)
        .bind(&new_job_exe.stdout)
        .bind(&new_job_exe.stderr)
        .bind(&new_job_exe.failure_reason)
        .execute(&self.pool)
        .await
        .map_err(|e| JobStoreError::DatabaseError(e.to_string()))?;

        Ok(())
    }

    async fn get_job_executions(&self, job_id: &Uuid) -> Result<Vec<JobExecution>, JobStoreError> {
        let result_rows = sqlx::query_as::<_, JobExecutionRow>(
            r#"
                SELECT * from job_executions
                WHERE job_id = $1
                ORDER BY attempt_num ASC
            "#,
        )
        .bind(job_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| JobStoreError::DatabaseError(e.to_string()))?;

        result_rows
            .into_iter()
            .map(JobExecution::try_from)
            .collect()
    }

    async fn update_job_execution(
        &self,
        job_execution: &JobExecution,
    ) -> Result<(), JobStoreError> {
        let duration_ms = job_execution
            .duration
            .map(|d| i64::try_from(d.as_millis()))
            .transpose()
            .map_err(|e| JobStoreError::DatabaseError(e.to_string()))?;

        let result = sqlx::query(
            r#"
                UPDATE job_executions
                SET
                    status = $1,
                    end_timestamp = $2,
                    duration_ms = $3,
                    exit_code = $4,
                    stdout = $5,
                    stderr = $6,
                    failure_reason = $7
                WHERE job_execution_id = $8
                "#,
        )
        .bind(job_execution.status.as_str())
        .bind(job_execution.end_timestamp)
        .bind(duration_ms)
        .bind(job_execution.exit_code)
        .bind(&job_execution.stdout)
        .bind(&job_execution.stderr)
        .bind(&job_execution.failure_reason)
        .bind(job_execution.job_execution_id)
        .execute(&self.pool)
        .await
        .map_err(|e| JobStoreError::DatabaseError(e.to_string()))?;

        if result.rows_affected() == 0 {
            return Err(JobStoreError::DatabaseError(
                "Job execution not found".to_string(),
            ));
        }

        Ok(())
    }
}
