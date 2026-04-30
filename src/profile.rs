use anyhow::{Result, bail};
use crate::github::{Job, Step};
use chrono::{DateTime, Duration, Utc};

#[derive(Debug, Clone)]
pub struct StackTrace {
    pub stack: Vec<String>,
    pub millis: u64,
}

impl StackTrace {
    pub fn from_job(job: &Job) -> Vec<StackTrace> {
        let workflow_name = job.workflow_name.as_deref().unwrap_or("<unknown-workflow>");

        job.steps
            .iter()
            .map(|step| StackTrace {
                stack: vec![
                    workflow_name.to_string(),
                    job.name.to_string(),
                    step.name.to_string(),
                ],
                millis: get_step_ms(&step),
            })
            .collect()
    }
}

#[derive(Debug, Clone)]
pub struct Profile {
    pub traces: Vec<StackTrace>,
}

impl Profile {
    pub fn from_jobs(jobs: &Vec<Job>) -> Self {
        let stacktrace: Vec<StackTrace> = jobs
            .iter()
            .flat_map(|job| StackTrace::from_job(job))
            .collect();
        
        Profile { traces: stacktrace } 
    }
}

fn get_step_ms(step: &Step) -> u64 {
    duration_ms(step.started_at, step.completed_at)
        .unwrap_or_default()
        .num_milliseconds() as u64
}

fn duration_ms(start: Option<DateTime<Utc>>, end: Option<DateTime<Utc>>) -> Result<Duration> {
    match (start, end) {
        (Some(s), Some(e)) => Ok(e - s),
        _ => bail!(
            "Can't' count time duration since either start.is_some={} either end.is_some=i{}",
            start.is_some(),
            end.is_some()
        ),
    }
}
