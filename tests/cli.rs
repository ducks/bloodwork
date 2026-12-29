use serde_json::Value;
use std::path::Path;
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
#[test]
fn pressure_ownership_and_limits() {
    let temp = tempfile::tempdir().unwrap();
    let p = temp.path();
    cli(&["study", "plan", "BW-002", "--max-modules", "2"], p, 2);
    cli(&["study", "plan", "BW-002", "--topology", "bogus"], p, 2);
    cli(&["study", "plan", "BW-002", "--query-profile"], p, 2);
    let comments: serde_json::Value = serde_json::from_slice(
        &cli(
            &[
                "study",
                "plan",
                "BW-002",
                "--experiment",
                "comments",
                "--language",
                "blood",
                "--query-profile",
            ],
            p,
            0,
        )
        .stdout,
    )
    .unwrap();
    assert_eq!(comments["jobs"][0]["edits"][0], "E21");
    assert_eq!(comments["jobs"][1]["edits"][0], "E04");
    assert_eq!(comments["limits"]["query_profile"], true);
    cli(&["study", "generate", "BW-002", "--dry-run"], p, 0);
    let dir = p.join("pressure-generated");
    assert!(!dir.exists());
    cli(&["study", "generate", "BW-002"], p, 0);
    assert!(dir.join("graph.dot").exists());
    cli(&["study", "clean", "BW-002", "--dry-run"], p, 0);
    assert!(dir.exists());
    cli(&["study", "clean", "BW-002"], p, 0);
    assert!(!dir.exists());
    std::os::unix::fs::symlink(temp.path(), dir).unwrap();
    cli(&["study", "clean", "BW-002"], p, 2);
}

#[test]
fn study_registry_and_manifest() {
    let tmp = tempfile::tempdir().unwrap();
    let list: Value =
        serde_json::from_slice(&cli(&["study", "list"], tmp.path(), 0).stdout).unwrap();
    for item in list.as_array().unwrap() {
        assert!(Path::new(item["definition"].as_str().unwrap()).is_file())
    }
    let plan: Value = serde_json::from_slice(
        &cli(
            &[
                "study",
                "plan",
                "BW-002",
                "--manifest",
                "studies/BW-002/heart.json",
                "--experiment",
                "baseline",
            ],
            tmp.path(),
            0,
        )
        .stdout,
    )
    .unwrap();
    assert_eq!(plan["planned_processes"], 33);
    assert_eq!(plan["jobs"][0]["edges"], 3);
    assert_eq!(plan["iterations"], 1);
}

#[test]
fn retry_plan_counts_setup_and_first_failure() {
    let temp = tempfile::tempdir().unwrap();
    let mut args = vec![
        "study",
        "plan",
        "BW-002",
        "--experiment",
        "repair-loop",
        "--language",
        "blood",
        "--iterations",
        "1",
        "--warmup",
        "0",
        "--retries",
        "50",
    ];
    for expected in [52, 53] {
        let plan: Value = serde_json::from_slice(&cli(&args, temp.path(), 0).stdout).unwrap();
        assert_eq!(plan["planned_processes"], expected);
        assert_eq!(plan["jobs"].as_array().unwrap().len(), 1);
        assert_eq!(plan["jobs"][0]["kind"], "repair-retries");
        assert_eq!(plan["jobs"][0]["edits"].as_array().unwrap().len(), 51);
        args.push("--prime-check");
    }
    cli(
        &["study", "plan", "BW-002", "--retries", "1"],
        temp.path(),
        2,
    );
    cli(
        &["study", "plan", "BW-002", "--retries", "0"],
        temp.path(),
        2,
    );
}

#[test]
fn fanout_requires_a_fixed_grouped_workload() {
    let temp = tempfile::tempdir().unwrap();
    let common = [
        "study",
        "plan",
        "BW-002",
        "--language",
        "blood",
        "--experiment",
        "repair-loop",
        "--retries",
        "50",
        "--enum-users",
    ];
    for (count, modules, groups, code) in [
        ("0", "96", "96", 2),
        ("97", "96", "96", 2),
        ("1", "4", "96", 2),
        ("1", "96", "4", 2),
        ("1", "96", "96", 0),
        ("96", "96", "96", 0),
    ] {
        let mut args = common.to_vec();
        args.extend([count, "--modules", modules, "--test-groups", groups]);
        cli(&args, temp.path(), code);
    }
}

#[test]
fn go_worker_failures_are_retained() {
    check_worker_failures(
        "go",
        "go",
        r#"#!/bin/sh
if [ "$1" = version ]; then echo "go version test"; exit 0; fi
while [ "$#" -gt 0 ] && [ "$1" != -o ]; do shift; done
printf '%s\n' '#!/bin/sh' 'echo malformed' > "$2"
chmod +x "$2"
"#,
    );
}

#[test]
fn python_worker_failures_are_retained() {
    check_worker_failures("python", "python3", "#!/bin/sh\necho malformed\n");
}

#[test]
fn zig_worker_failures_are_retained() {
    check_worker_failures(
        "zig",
        "zig",
        r#"#!/bin/sh
if [ "$1" = version ]; then echo 0.17.1; exit 0; fi
for flag in "$@"; do
    case "$flag" in
        -femit-bin=*) path=${flag#*=} ;;
    esac
done
printf '%s\n' '#!/bin/sh' 'echo malformed' > "$path"
chmod +x "$path"
"#,
    );
}

fn check_worker_failures(lang: &str, tool: &str, script: &str) {
    use std::os::unix::fs::PermissionsExt;
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let run = |path: &std::ffi::OsStr| {
        let out = Command::new(env!("CARGO_BIN_EXE_bloodwork"))
            .env("PATH", path)
            .args([
                "workloads",
                "run",
                "icecream",
                "--language",
                lang,
                "--output",
            ])
            .arg(root)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        let answer: Value = serde_json::from_slice(&out.stdout).unwrap();
        let id = answer["id"].as_str().unwrap();
        cli(&["results", "verify", id], root, 0);
        let dir = root.join(id);
        assert!(!dir.join(format!("result-0-{lang}.json")).exists());
        std::fs::read_to_string(dir.join("measurements.jsonl"))
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str::<Value>(line).unwrap())
            .collect::<Vec<_>>()
    };
    let blocked = run(root.as_os_str());
    assert_eq!(blocked[0]["status"], "blocked");

    let fake = root.join(tool);
    std::fs::write(&fake, script).unwrap();
    std::fs::set_permissions(fake, std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = std::env::join_paths(
        std::iter::once(root.to_path_buf())
            .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
    )
    .unwrap();
    let rows = run(&path);
    let worker = rows.last().unwrap();
    assert_eq!(worker["stdout"], "malformed\n");
    assert_eq!(worker["status"], "failed");
    assert_eq!(worker["validated"], false);
}

#[test]
fn execution_workers_are_scoped_to_soft_serve() {
    for lang in ["go", "python", "zig"] {
        let output = tempfile::tempdir().unwrap();
        cli(
            &["bench", "run", "--suite", "compilation", "--language", lang],
            output.path(),
            2,
        );
        cli(
            &["study", "plan", "BW-002", "--language", lang],
            output.path(),
            2,
        );
    }
}
