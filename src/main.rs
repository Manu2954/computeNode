mod executor;
mod job;
mod job_store;
mod manager;

use crate::job::JobStatus;
use crate::manager::JobManager;
use std::env;
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH}; // use - import types or funcs into scope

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
    let id = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis();

    println!("Job {}: {:?}", id, JobStatus::Pending);

    let mut job_manager: JobManager = JobManager::new();

    match job_manager.submit(script, id) {
        Ok(()) => {
            let result = job_manager.get(id).unwrap();
            println!("\n--- JOB RESULT ---");
            println!("Job ID: {}", result.id);
            println!("Status: {:?}", result.status);
            println!("Duration: {} ms", result.duration.as_millis());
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
