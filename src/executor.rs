use crate::job::JobResult;
use crate::job::JobStatus;

use std::io;
use std::process::Command;
use std::time::Instant;

pub fn run_job(script: &str, id: u128) -> Result<JobResult, io::Error> {
    let start = Instant::now();

    println!("Job {}: {:?}", id, JobStatus::Running);

    let output = Command::new("python3").arg(script).output()?;

    let dur_ms = start.elapsed();

    let status;
    if output.status.success() {
        status = JobStatus::Completed;
        println!("Job {}: {:?}", id, JobStatus::Completed);
    } else {
        status = JobStatus::Failed;
        println!("Job {}: {:?}", id, JobStatus::Failed);
    };

    let result = JobResult {
        id,
        stdout: String::from_utf8_lossy(&output.stdout).to_string(),
        stderr: String::from_utf8_lossy(&output.stderr).to_string(),
        status: status,
        exit_code: output.status.code(),
        duration_ms: dur_ms,
    };

    Ok(result)
}
