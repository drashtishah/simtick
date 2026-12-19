mod archive;
mod attribution;
mod compare;
mod destination;
mod examples;
mod export;
mod guidance;
mod history;
mod ids;
mod inspect;
mod io;
mod lineage;
mod modes;
mod query;
mod review;
mod run;
mod search;
mod sectors;
mod sensitivity;

use clap::{Parser, Subcommand};
use examples::Example;
use ids::{RunId, SearchId};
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
        #[command(flatten)]
        generation: modes::Options,
    },
    /// List worldwide WDI coverage or inspect one calibrated synthetic profile.
    Economies { code: Option<String> },
    /// Fit quarterly activity to an observed driver and score held-out quarters.
    Exposure {
        /// Study JSON or - for stdin.
        #[arg(required_unless_present_any=["example","schema"])]
        file: Option<PathBuf>,
        /// Print a fictional study.
        #[arg(long, conflicts_with_all=["file","schema"])]
        example: bool,
        /// Print the study input schema.
        #[arg(long, conflicts_with = "file")]
        schema: bool,
    },
    /// Print the versioned experiment JSON Schema.
    Schema {
        /// Return the standalone economic scenario schema.
        #[arg(long)]
        scenario: bool,
        /// Return the schema for a declared strategy search.
        #[arg(long, conflicts_with = "scenario")]
        search: bool,
    },
    /// Choose a rule on shared discovery seeds, then test only that rule on fresh seeds.
    Search {
        /// JSON declaration or - for stdin.
        #[arg(required_unless_present_any=["example","verify"])]
        file: Option<PathBuf>,
        /// Print an editable declaration without running it.
        #[arg(long, conflicts_with_all=["file","verify"])]
        example: bool,
        /// Check the declaration before starting any runs.
        #[arg(long, requires = "file")]
        validate: bool,
        /// Check the selection, regenerate and replay every run in this search.
        #[arg(long, conflicts_with = "file", value_name = "SEARCH_ID")]
        verify: Option<String>,
    },
    /// Generate a market directly from a scenario file or stdin. Omit the file for the built-in scenario.
    Generate {
        scenario: Option<PathBuf>,
        #[command(flatten)]
        generation: modes::Options,
        #[arg(long)]
        seed: u64,
        /// Print just one close, including the shocks, earnings and valuations.
        #[arg(long, conflicts_with = "full")]
        month: Option<u32>,
        /// Output all frames in Market format. Without a selection, print a short summary.
        #[arg(long)]
        full: bool,
    },
    /// Resolve defaults and check the controlled change without writing anything.
    Validate { plan: PathBuf },
    /// Run the plan from a JSON file or - for stdin.
    Run { plan: PathBuf },
    /// Attribute net returns by seed, phase and stock on verified, replayed runs.
    Attribution {
        #[arg(long)]
        run: String,
        /// A second study on identical markets. Report its effect minus the first.
        #[arg(long)]
        against: Option<String>,
    },
    /// Repeat a rule comparison at another trading cost. Defaults to the 64-seed cap study.
    CostSensitivity {
        /// Start with a saved rule comparison instead of the built-in zero-fee trial.
        #[arg(long)]
        run: Option<String>,
        /// Second one-way trading cost in basis points.
        #[arg(long, default_value_t = 25.0)]
        cost_bps: f64,
    },
    /// Generate a new run from the exact saved plan and seeds, then compare results.
    Reproduce {
        run_id: String,
        /// Read the original from a different project. Write the new run under --project.
        #[arg(long, value_name = "DIR")]
        from: Option<PathBuf>,
    },
    /// Compare two saved runs. Differences use right minus left on the same seeds.
    Compare {
        left: String,
        right: String,
        /// Read the left run from a different project, such as an archive.
        #[arg(long, value_name = "DIR")]
        from: Option<PathBuf>,
    },
    /// Copy and verify a completed run and its findings, keeping the original.
    Archive {
        run_id: String,
        /// Destination project. Defaults to a sibling archive outside the working folder for .simtick.
        #[arg(long, value_name = "DIR")]
        to: Option<PathBuf>,
    },
    /// Resume the latest attempt, or a particular run.
    Status {
        #[arg(long)]
        run: Option<String>,
    },
    /// List completed and failed attempts, newest first.
    History {
        /// Check each run, verify completed searches and show details alongside their IDs.
        #[arg(long)]
        details: bool,
    },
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
        /// Also rebuild each market from the saved plan and seed and compare its hash.
        #[arg(long)]
        regenerate: bool,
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
    if summary.get("generation").is_none() {
        summary["generation"] = json!(simtick::scenario::Generation::default());
    }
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
    pub fn execute(self) -> Result<Vec<u8>> {
        let p = &self.project;
        let locate = |id: &RunId| query::locate(p, id);
        let value = match self.command {
            Command::Capabilities => Ok(guidance::capabilities()),
            Command::Example {
                example,
                generation,
            } => Ok(json!(generation.plan(example)?)),
            Command::Economies { code } => modes::catalogue(code),
            Command::Exposure { schema: true, .. } => {
                Ok(json!(schemars::schema_for!(simtick::exposure::Study)))
            }
            Command::Exposure {
                file: Some(file), ..
            } => {
                let bytes = io::input_bytes(&file)?;
                // Serde also accepts positional arrays for named structs. Require
                // labelled growth rates and preserve duplicate-key errors.
                let study = io::parse::<simtick::exposure::Study>(&bytes).map_err(|mut e| {
                    e.hint =
                        "Compare with simtick exposure --schema and simtick exposure --example"
                            .into();
                    e
                })?;
                let shape: Value = io::parse(&bytes)?;
                if !shape["observations"]
                    .as_array()
                    .is_some_and(|rows| rows.iter().all(Value::is_object))
                {
                    return Err(Error::new(
                        "invalid_json",
                        "observations",
                        "Use a named study object and named observations",
                        "See simtick exposure --example",
                    ));
                }
                Ok(json!(study.evaluate()?))
            }
            Command::Exposure { .. } => Ok(json!({
                "series":"Fictional ferry", "driver":"Regional output", "activity":"Passengers",
                "train_through":"2024-Q4",
                "observations":[
                    {"quarter":"2024-Q1","driver_yoy_pct":10,"activity_yoy_pct":21},
                    {"quarter":"2024-Q2","driver_yoy_pct":-10,"activity_yoy_pct":-19},
                    {"quarter":"2024-Q3","driver_yoy_pct":0,"activity_yoy_pct":0},
                    {"quarter":"2024-Q4","driver_yoy_pct":5,"activity_yoy_pct":10.25},
                    {"quarter":"2025-Q1","driver_yoy_pct":10,"activity_yoy_pct":20},
                    {"quarter":"2025-Q2","driver_yoy_pct":-10,"activity_yoy_pct":-17}
                ]
            })),
            Command::Schema { search: true, .. } => {
                Ok(json!(schemars::schema_for!(search::Search)))
            }
            Command::Schema {
                scenario: false, ..
            } => Ok(json!(schemars::schema_for!(Plan))),
            Command::Schema { scenario: true, .. } => {
                Ok(json!(schemars::schema_for!(simtick::scenario::Scenario)))
            }
            Command::Search {
                verify: Some(id), ..
            } => search::verify(p, &SearchId::try_from(id)?),
            Command::Search {
                file: Some(file),
                validate,
                ..
            } => io::input::<search::Search>(&file)?.start(p, validate),
            Command::Search { .. } => search::demo(),
            Command::Generate {
                scenario,
                generation,
                seed,
                month,
                full,
            } => return examples::generate(scenario.as_deref(), seed, month, full, generation),
            Command::Validate { plan } => {
                let plan: Plan = io::input(&plan)?;
                let d = plan.validate()?;
                Ok(
                    json!({"valid":true,"stage":"static","resolved":plan,"change":d.change,
                "next":"Check review --plan PLAN. Eligibility and numeric ranges are reevaluated during run."}),
                )
            }
            Command::Run { plan } => {
                let mut out = json!(run::run(p, io::input(&plan)?)?);
                add_commands(&mut out, p);
                Ok(out)
            }
            Command::Attribution { run, against } => attribution::report(
                p,
                RunId::try_from(run)?,
                against.map(RunId::try_from).transpose()?,
            ),
            Command::CostSensitivity { run, cost_bps } => sensitivity::sensitivity(
                p,
                run.map(RunId::try_from).transpose()?,
                simtick::units::BasisPoints::new(cost_bps),
            ),
            Command::Reproduce { run_id, from } => {
                lineage::reproduce(p, from.as_deref().unwrap_or(p), &RunId::try_from(run_id)?)
            }
            Command::Compare { left, right, from } => {
                let left = RunId::try_from(left)?;
                let right = RunId::try_from(right)?;
                let (report, _) = compare::compare_runs(
                    &query::locate(from.as_deref().unwrap_or(p), &left)?,
                    &left,
                    &locate(&right)?,
                    &right,
                )?;
                Ok(json!(report))
            }
            Command::Archive { run_id, to } => {
                export::archive_run(p, &RunId::try_from(run_id)?, to.as_deref())
            }
            Command::Status { run } => query::status(p, run.map(RunId::try_from).transpose()?),
            Command::History { details: true } => history::details(p),
            Command::History { details: false } => query::history(p),
            Command::Inspect { run, seed, month } => {
                let run = RunId::try_from(run)?;
                let dir = locate(&run)?;
                let prefix = format!("{seed}/");
                archive::verify_selected(&dir, &run, |name| name.starts_with(&prefix))?;
                inspect::inspect(&dir, seed, month)
            }
            Command::Logs { run, filter } => {
                let run = RunId::try_from(run)?;
                query::logs(&locate(&run)?, &run, filter)
            }
            Command::Verify { run, regenerate } => {
                let run = RunId::try_from(run)?;
                let (plan, manifest) = archive::verify(&locate(&run)?, &run)?;
                let count = if regenerate {
                    Some(run::regenerate(&plan, &manifest)?)
                } else {
                    None
                };
                Ok(
                    json!({"verified":true,"run_id":run,"matched_files":manifest.sha256.len(),
                    "engine":manifest.engine,"generator":manifest.generator,"build":manifest.build,
                    "regenerated_markets":count}),
                )
            }
            Command::Replay { run } => {
                let run = RunId::try_from(run)?;
                run::replay(&locate(&run)?, &run)
            }
            Command::Review {
                run: Some(id),
                blind,
                ..
            } => {
                let id = RunId::try_from(id)?;
                review::report(&locate(&id)?, &id, blind)
            }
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
            Command::Answer { run, file } => {
                let run = RunId::try_from(run)?;
                review::answer(&locate(&run)?, &run, &file)
            }
        }?;
        io::line(&value)
    }
}
