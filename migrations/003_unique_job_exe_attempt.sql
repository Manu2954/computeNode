ALTER TABLE job_executions
ADD CONSTRAINT unique_job_attempt
UNIQUE (job_id, attempt_num);
