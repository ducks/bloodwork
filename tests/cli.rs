use serde_json::Value;
use std::process::{Command, Output};
fn cli(args: &[&str], p: &std::path::Path, code: i32) -> Output {
    let output = Command::new(env!("CARGO_BIN_EXE_bloodwork"))
        .args(args)
        .arg("--output")
        .arg(p)
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(code),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    output
}
#[test]
fn evaluation_bundle() {
    let temp = tempfile::tempdir().unwrap();
    let p = temp.path();
    let v: Value =
        serde_json::from_slice(&cli(&["eval", "dry-run", "004-fifo-queue"], p, 0).stdout).unwrap();
    let id = v["id"].as_str().unwrap();
    let d = p.join(id);
    assert_eq!(v["evaluation"]["simulated"], true);
    assert_eq!(v["evaluation"]["correct"], true);
    assert_eq!(std::fs::read_dir(d.join("workspace")).unwrap().count(), 1);
    cli(&["results", "verify", id], p, 0);
    cli(&["results", "compare", id, id], p, 0);
    let md = cli(&["report", id], p, 0);
    assert_eq!(
        md.stdout,
        std::fs::read(d.join("report.md"))
            .unwrap()
            .into_iter()
            .chain(std::iter::once(10))
            .collect::<Vec<_>>()
    );
    let doc: Value = serde_json::from_slice(&cli(&["report", id, "--json"], p, 0).stdout).unwrap();
    assert_eq!(doc["metadata"]["schema"], 1);
    std::fs::write(d.join("measurements.jsonl"), "invalid").unwrap();
    cli(&["results", "verify", id], p, 2);
}
#[test]
fn workload_and_report() {
    let tmp = tempfile::tempdir().unwrap();
    let out = cli(&["workloads", "run", "icecream", "--trace"], tmp.path(), 0);
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["metrics"]["delivered"], 1);
    cli(&["report", "latest"], tmp.path(), 0);
    cli(&["experiments", "show", "999"], tmp.path(), 2);
}
#[test]
fn missing_compiler() {
    let tmp = tempfile::tempdir().unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_bloodwork"))
        .env("PATH", tmp.path())
        .args(["experiments", "run", "003", "--output"])
        .arg(tmp.path())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["003"], "blocked")
}
