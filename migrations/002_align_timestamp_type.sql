ALTER TABLE job_executions
    ALTER COLUMN start_timestamp TYPE BIGINT
        USING (EXTRACT(EPOCH FROM start_timestamp) * 1000)::BIGINT,
    ALTER COLUMN end_timestamp TYPE BIGINT
        USING (EXTRACT(EPOCH FROM end_timestamp) * 1000)::BIGINT;
