CREATE TABLE jobs (
    job_id UUID PRIMARY KEY,
    runtime TEXT NOT NULL,
    script_path TEXT NOT NULL,
    cpu_limit_millicores BIGINT NOT NULL,
    memory_limit_bytes BIGINT NOT NULL,
    timeout_ms BIGINT NOT NULL,
    is_retry_safe BOOLEAN NOT NULL DEFAULT FALSE,
    created_at BIGINT NOT NULL,
    last_changed_at BIGINT NOT NULL,
    current_attempt INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE job_executions (
    job_execution_id UUID PRIMARY KEY,
    job_id UUID NOT NULL REFERENCES jobs(job_id),
    attempt_num INTEGER NOT NULL,
    status TEXT NOT NULL,
    start_timestamp TIMESTAMPTZ,
    end_timestamp TIMESTAMPTZ,
    duration_ms BIGINT,
    exit_code INTEGER,
    stdout TEXT,
    stderr TEXT,
    failure_reason TEXT
);
