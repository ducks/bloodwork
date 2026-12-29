#![recursion_limit = "256"]
use anyhow::{Context, Result, bail, ensure};
use clap::Parser;
use serde::{Deserialize, Serialize};
use serde_json::{Value as V, json};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    time::Instant,
};
mod bench;
mod eval;
mod experiments;
mod ice;
mod lab;
mod pressure;
use lab::*;

#[derive(Parser, Serialize, Deserialize)]
#[command(
    version,
    about = "Bloodwork • reproducible language experiments",
    after_help = "study list | study show/plan/generate/run/report/compare/export/reproduce/clean BW-002\ndoctor | version | experiments list/show ID/run ID/run --all\nworkloads list/run icecream/compare icecream | verify icecream\nbench list/run | results list/show/verify/compare | report ID\neval list/prepare TASK/dry-run TASK"
)]
struct Args {
    #[command(flatten)]
    pressure: pressure::Options,
    #[arg(num_args=1..)]
    command: Vec<String>,
    #[arg(long)]
    json: bool,
    #[arg(long)]
    all: bool,
    #[arg(long)]
    trace: bool,
    #[arg(long,default_value="markdown",value_parser=["markdown","json"])]
    format: String,
    #[arg(long, default_value = "results")]
    output: PathBuf,
    #[arg(long)]
    scenario: Option<PathBuf>,
    #[arg(long,value_parser=["rust","blood","go","python","zig"])]
    language: Option<String>,
    #[arg(long)]
    suite: Option<String>,
    #[arg(long)]
    smoke: bool,
    #[arg(long, default_value_t = 0)]
    generate: u32,
    #[arg(long, default_value_t = 42)]
    seed: u64,
    #[arg(long, default_value_t = 1)]
    warmup: u32,
    #[arg(long, default_value_t = 5)]
    iterations: u32,
    #[arg(long, default_value_t = 60)]
    timeout: u64,
}
impl Args {
    fn word(&self, i: usize) -> &str {
        self.command.get(i).map(String::as_str).unwrap_or_default()
    }
}
fn run() -> Result<bool> {
    if std::env::args().nth(1).as_deref() == Some("worker") {
        bench::worker(&std::env::args().nth(2).context("input")?)?;
        return Ok(true);
    }
    handle_interrupts();
    let mut a = Args::parse();
    if a.word(0) == "version" {
        println!("{}", env!("CARGO_PKG_VERSION"));
        return Ok(true);
    }
    let here = std::env::current_dir()?;
    let root = here
        .ancestors()
        .find(|p| p.join("workloads/icecream/SPEC.md").is_file())
        .context("run from a Bloodwork checkout")?;
    a.output = here.join(&a.output);
    if let Some(p) = &mut a.scenario {
        *p = here.join(&*p)
    }
    if let Some(p) = &mut a.pressure.manifest {
        *p = here.join(&*p)
    }
    std::env::set_current_dir(root)?;
    ensure!(
        a.timeout > 0 && a.iterations > 0 && a.iterations.checked_add(a.warmup).is_some(),
        "invalid limits"
    );
    ensure!(
        matches!(a.language.as_deref(), None | Some("rust" | "blood"))
            || matches!(
                (a.word(0), a.word(1), a.suite.as_deref()),
                ("workloads", "run" | "compare", None) | ("bench", "run", None | Some("execution"))
            ),
        "This worker is available for Soft Serve and execution benchmarks only"
    );
    if a.smoke {
        a.iterations = 1;
        a.warmup = 0
    }
    if a.word(0) == "study" && a.word(1) == "list" {
        println!(
            "{}",
            serde_json::to_string_pretty(&read("studies/registry.json")?)?
        );
        return Ok(true);
    }
    if a.word(0) == "study" {
        return pressure::dispatch(a);
    }
    let v = match (a.word(0), a.word(1)) {
        ("doctor", _) => doctor(true),
        ("experiments", "list" | "show") => experiments::list(a.word(2))?,
        ("workloads", "list") => json!(["icecream"]),
        ("eval", "list") => json!(paths("evaluations/tasks")?),
        ("bench", "list") => read("benchmarks/suites.json")?,
        ("results", _) | ("report", _) => return display(&a),
        ("experiments", "run")
        | ("workloads", "run" | "compare")
        | ("verify", "icecream")
        | ("eval", "prepare" | "dry-run")
        | ("bench", "run") => {
            let mut r = Run::new(&a)?;
            let result = match a.word(0) {
                "experiments" => experiments::run(&a, &mut r),
                "workloads" => ice::run(&a, &mut r),
                "verify" => ice::verify(&mut r),
                "bench" => bench::run(&a, &mut r),
                _ => eval::run(&a, &mut r),
            };
            if let Err(e) = result {
                r.note(
                    "runner",
                    "infrastructure_error",
                    json!(clean(&format!("{e:#}"))),
                );
            }
            let ok = r.finish(&a)?;
            println!("{}", serde_json::to_string_pretty(&r.answer)?);
            return Ok(ok);
        }
        _ => bail!("unknown command, see --help"),
    };
    println!("{}", serde_json::to_string_pretty(&v)?);
    Ok(true)
}
fn main() {
    match run() {
        Ok(true) => (),
        Ok(false) => std::process::exit(1),
        Err(e) => {
            eprintln!("{}", json!({"error":format!("{e:#}")}));
            std::process::exit(2)
        }
    }
}
