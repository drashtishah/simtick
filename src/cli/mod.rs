mod archive;
mod examples;
mod guidance;
mod inspect;
mod io;
mod query;
mod review;
mod run;

use clap::{Parser, Subcommand};
use examples::Example;
use serde_json::{Value, json};
use simtick::{Error, Result, experiment::Plan};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    version,
    about = "Run paired equity experiments on fictional markets.",
    after_help = "Try simtick example | simtick run -\nUse simtick capabilities for assumptions, available metrics and commands."
)]
pub struct Cli {
    /// Directory holding runs and findings. Defaults to .simtick in the current directory.
    #[arg(long, global = true, default_value = ".simtick")]
    project: PathBuf,
    /// JSON is the default for every data command.
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Discover rules, defaults, units, assumptions and next commands.
    Capabilities,
    /// Print an editable experiment plan to stdout.
    Example {
        #[arg(value_enum, default_value = "cap")]
        example: Example,
    },
    /// Print the versioned experiment JSON Schema.
    Schema,
    /// Resolve defaults and check the controlled change without writing anything.
    Validate { plan: PathBuf },
    /// Run the plan from a JSON file or - for stdin.
    Run { plan: PathBuf },
    /// Resume the latest attempt, or a particular run.
    Status {
        #[arg(long)]
        run: Option<String>,
    },
    /// List completed and failed attempts, newest first.
    History,
    /// Inspect phase results or the stock contributions at one monthly close.
    Inspect {
        #[arg(long)]
        run: String,
        #[arg(long)]
        seed: u64,
        #[arg(long)]
        month: Option<u32>,
    },
    /// Filter recorded decision events and valuation warnings.
    Logs {
        #[arg(long)]
        run: String,
        #[command(flatten)]
        filter: query::Filter,
    },
    /// Check all required evidence files against their saved SHA-256 hashes.
    Verify {
        #[arg(long)]
        run: String,
    },
    /// Verify, recalculate both portfolios on saved markets and compare the evidence.
    Replay {
        #[arg(long)]
        run: String,
    },
    /// Retrieve planning or post-run questions. Use --plan FILE or --run ID.
    Review {
        #[arg(long, conflicts_with = "plan", required_unless_present = "plan")]
        run: Option<String>,
        #[arg(long)]
        plan: Option<PathBuf>,
        /// Omit all saved answers for an independent review.
        #[arg(long, requires = "run")]
        blind: bool,
    },
    /// Append a finding using the answer_format shown by review. FILE can be -.
    Answer {
        #[arg(long)]
        run: String,
        file: PathBuf,
    },
}

// Keep the stored report portable. Add location-aware argument vectors on output.
fn add_commands(summary: &mut Value, project: &std::path::Path) {
    if let Some(steps) = summary["next"].as_array() {
        let argv: Vec<Vec<_>> = steps
            .iter()
            .filter_map(Value::as_str)
            .map(|step| {
                let mut args = vec![
                    "simtick".to_string(),
                    "--project".to_string(),
                    project.display().to_string(),
                ];
                args.extend(step.split_whitespace().map(String::from));
                args
            })
            .collect();
        summary["next_argv"] = json!(argv);
    }
}

impl Cli {
    pub fn execute(self) -> Result<Value> {
        let p = &self.project;
        let locate = |id: &str| query::locate(p, id);
        match self.command {
            Command::Capabilities => Ok(guidance::capabilities()),
            Command::Example { example } => Ok(json!(examples::example(example)?)),
            Command::Schema => Ok(json!(schemars::schema_for!(Plan))),
            Command::Validate { plan } => {
                let plan: Plan = io::input(&plan)?;
                let d = plan.validate()?;
                Ok(
                    json!({"valid":true,"stage":"static","resolved":plan,"change":d.change,
                "next":"Check review --plan PLAN. Eligibility and numeric ranges are reevaluated during run."}),
                )
            }
            Command::Run { plan } => {
                let mut out = run::run(p, io::input(&plan)?)?;
                add_commands(&mut out, p);
                Ok(out)
            }
            Command::Status { run } => query::status(p, run),
            Command::History => query::history(p),
            Command::Inspect { run, seed, month } => {
                let dir = locate(&run)?;
                let prefix = format!("{seed}/");
                archive::verify_selected(&dir, &run, |name| name.starts_with(&prefix))?;
                inspect::inspect(&dir, seed, month)
            }
            Command::Logs { run, filter } => query::logs(&locate(&run)?, &run, filter),
            Command::Verify { run } => {
                let (_, manifest) = archive::verify(&locate(&run)?, &run)?;
                Ok(
                    json!({"verified":true,"run_id":run,"matched_files":manifest.sha256.len(),"engine":manifest.engine,"generator":manifest.generator}),
                )
            }
            Command::Replay { run } => run::replay(&locate(&run)?, &run),
            Command::Review {
                run: Some(id),
                blind,
                ..
            } => review::report(&locate(&id)?, &id, blind),
            Command::Review {
                plan: Some(path), ..
            } => {
                let plan: Plan = io::input(&path)?;
                plan.validate()?;
                Ok(guidance::checklist(&plan, None))
            }
            Command::Review { .. } => Err(Error::new(
                "usage",
                "review",
                "Missing input",
                "Use --plan PLAN or --run ID",
            )),
            Command::Answer { run, file } => review::answer(&locate(&run)?, &run, &file),
        }
    }
}
