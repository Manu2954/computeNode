use std::env; // use - import types or funcs into scope
use std::io;
use std::process::{Command, ExitCode};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

struct JobResult {
    id: u128,
    stdout: String,
    stderr: String,
    status: JobStatus,
    exit_code: Option<i32>,
    duration_ms: u128,
}

#[derive(Debug)]
enum JobStatus {
    Pending,
    Running,
    Completed,
    Failed,
}

fn run_job(script: &str) -> Result<JobResult, io::Error> {
    let id = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis();

    println!("Job {}: {:?}", id, JobStatus::Pending);

    let start = Instant::now();

    println!("Job {}: {:?}", id, JobStatus::Running);

    let output = Command::new("python3").arg(script).output()?;

    let dur_ms = start.elapsed().as_millis();

    let status = if output.status.success() {
        JobStatus::Completed
    } else {
        JobStatus::Failed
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

fn main() -> ExitCode {
    // main - entry point
    let args: Vec<String> = env::args().collect(); //let - creates a variable binding
    // Vec is a growable collection of string more like a vector in cpp
    // en::args() reads cli args

    if args.len() < 3 || args[1] != "run" {
        eprintln!("Usage: computenode run <script.py>");
        return ExitCode::FAILURE;
    }

    for argument in env::args() {
        println!("{argument}");
    }

    let script = &args[2];

    match run_job(script) {
        Ok(result) => {
            println!("\n--- JOB RESULT ---");
            println!("Job ID: {}", result.id);
            println!("Status: {:?}", result.status);
            println!("Duration: {} ms", result.duration_ms);
            println!("Exit Code: {:?}", result.exit_code);

            println!("\n--- STDOUT ---");
            println!("{}", result.stdout);

            println!("--- STDERR ---");
            println!("{}", result.stderr);
            match result.status {
                JobStatus::Completed => ExitCode::SUCCESS,
                JobStatus::Failed => ExitCode::FAILURE,
                _ => ExitCode::FAILURE,
            }
        }

        Err(error) => {
            eprintln!("Failed to launch job: {}", error);
            ExitCode::FAILURE
        }
    }
}
