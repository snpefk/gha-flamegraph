use std::fs::File;
use std::io::BufWriter;
use std::path::PathBuf;

use anyhow::{bail, Context, Result};
use clap::Parser;
use gha_flamegraph::flamegraph::render_svg;
use gha_flamegraph::github::GitHub;
use gha_flamegraph::profile::Profile;

/// gha-flamegraph: turn a GitHub Actions workflow run into a flamegraph SVG.
#[derive(Debug, Parser)]
#[command(version, about)]
struct Cli {
    /// Repository in `owner/name` form (e.g. `octocat/Hello-World`).
    #[arg(long)]
    repo: String,

    /// Workflow run ID to inspect.
    #[arg(long)]
    run_id: u64,

    /// GitHub token. Falls back to GHA_FLAMEGRAPH_GITHUB_TOKEN.
    #[arg(long, env = "GHA_FLAMEGRAPH_GITHUB_TOKEN", hide_env_values = true)]
    token: String,

    /// Path for the rendered SVG flamegraph. Defaults to `flamegraph.svg`
    /// in the current directory.
    #[arg(long, value_name = "PATH", default_value = "flamegraph.svg")]
    output: PathBuf,
}

fn parse_repo(repo: &str) -> Result<(&str, &str)> {
    let (owner, name) = repo
        .split_once('/')
        .with_context(|| format!("--repo must be `owner/name`, got `{repo}`"))?;
    if owner.is_empty() || name.is_empty() {
        bail!("--repo must be `owner/name`, got `{repo}`");
    }
    Ok((owner, name))
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let (owner, name) = parse_repo(&cli.repo)?;

    let gh = GitHub::new(cli.token)?;

    let jobs = gh.run_jobs(owner, name, cli.run_id).await?;
    let profile = Profile::from_jobs(&jobs);

    let first_job = jobs.first().unwrap();
    let title = format!(
        "{} #{}",
        first_job.workflow_name.as_deref().unwrap_or(&cli.repo),
        first_job.run_id
    );

    let file = File::create(&cli.output)
        .with_context(|| format!("creating flamegraph SVG at {}", cli.output.display()))?;
    let writer = BufWriter::new(file);
    render_svg(&profile, &title, writer)?;
    eprintln!("Wrote flamegraph to {}", cli.output.display());
    
    Ok(())
}
