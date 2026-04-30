use anyhow::{Context, Result, bail};
use chrono::{DateTime, Utc};
use reqwest::header::AUTHORIZATION;
use serde::{Deserialize, Serialize};

const GITHUB_API: &str = "https://api.github.com";
const USER_AGENT: &str = concat!("gha-flamegraph/", env!("CARGO_PKG_VERSION"));

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Job {
    pub id: u64,
    pub run_id: u64,
    pub name: String,
    pub status: String,
    pub conclusion: Option<String>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub html_url: Option<String>,
    pub runner_name: Option<String>,
    pub runner_group_name: Option<String>,
    #[serde(default)]
    pub labels: Vec<String>,
    #[serde(default)]
    pub steps: Vec<Step>,
    pub workflow_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Step {
    pub name: String,
    pub status: String,
    pub conclusion: Option<String>,
    pub number: u32,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
struct JobsPage {
    total_count: u64,
    jobs: Vec<Job>,
}

/// Thin GitHub REST client
pub struct GitHub {
    http: reqwest::Client,
}

// TODO: add caching
impl GitHub {
    pub fn new(token: String) -> Result<Self> {
        let mut headers = reqwest::header::HeaderMap::new();

        headers.insert(AUTHORIZATION, format!("Bearer {}", token).parse()?);
        headers.insert("Accept", "application/vnd.github+json".parse()?);
        headers.insert("X-GitHub-Api-Version", "2022-11-28".parse()?);

        let http = reqwest::Client::builder()
            .user_agent(USER_AGENT)
            .default_headers(headers)
            .build()
            .context("building HTTP client")?;
        Ok(Self { http })
    }

    pub async fn run_jobs(&self, owner: &str, repo: &str, run_id: u64) -> Result<Vec<Job>> {
        let mut jobs = Vec::new();
        let mut i = 1;

        loop {
            let url = format!(
                "{GITHUB_API}/repos/{owner}/{repo}/actions/runs/{run_id}/jobs\
                 ?per_page=100&page={i}&filter=latest"
            );
            let page: JobsPage = self.get_json(&url).await?;
            let received = page.jobs.len();
            jobs.extend(page.jobs);
            if received < 100 || jobs.len() as u64 >= page.total_count {
                break;
            }
            i += 1;
        }
        Ok(jobs)
    }

    async fn get_json<T: for<'de> Deserialize<'de>>(&self, url: &str) -> Result<T> {
        let resp = self
            .http
            .get(url)
            .send()
            .await
            .with_context(|| format!("GET {url}"))?;

        let status = resp.status();
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            bail!("GitHub API {status} for {url}: {body}");
        }
        resp.json::<T>()
            .await
            .with_context(|| format!("decoding response from {url}"))
    }
}
