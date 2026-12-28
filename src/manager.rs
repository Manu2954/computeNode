use crate::executor::run_job;
use crate::job::JobResult;

use std::collections::HashMap;
use std::io;

pub struct JobManager {
    jobs: HashMap<u128, JobResult>,
}

impl JobManager {
    pub fn new() -> Self {
        Self {
            jobs: HashMap::new(),
        }
    }

    pub fn submit(&mut self, script: &str, id: u128) -> Result<(), io::Error> {
        let result = run_job(script, id)?;

        self.jobs.insert(id, result);

        Ok(())
    }

    pub fn get(&self, id: u128) -> Option<&JobResult> {
        return self.jobs.get(&id);
    }
}
