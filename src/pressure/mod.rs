use super::*;
mod generator;
mod measure;
pub mod report;
use generator::*;
const ROOT: &str = "studies/BW-002";
fn registry() -> Result<V> {
    let studies = read("studies/registry.json")?;
    let entry = studies
        .as_array()
        .context("study registry")?
        .iter()
        .find(|v| v["id"] == "BW-002")
        .context("BW-002 is missing")?;
    let definition = read(entry["definition"].as_str().context("study definition")?)?;
    ensure!(
        entry["id"] == definition["id"] && entry["name"] == definition["name"],
        "inconsistent registry"
    );
    Ok(definition)
}
#[derive(clap::Args, Serialize, Deserialize, Clone)]
pub struct Options {
    #[arg(long, default_value = "smoke")]
    profile: String,
    #[arg(long)]
    #[serde(skip)]
    pub(crate) manifest: Option<PathBuf>,
    #[arg(long)]
    inference_ms: Option<u64>,
    #[arg(long)]
    reset_every: Option<usize>,
    #[arg(long)]
    project_size: Option<String>,
    #[arg(long)]
    modules: Option<usize>,
    #[arg(long)]
    functions: Option<usize>,
    #[arg(long)]
    experiment: Option<String>,
    #[arg(long)]
    topology: Option<String>,
    #[arg(long)]
    edit: Option<String>,
    #[arg(long, default_value = "hub")]
    target: String,
    #[arg(long)]
    edits: Option<usize>,
    #[arg(long, default_value = "local")]
    session: String,
    #[arg(long, default_value = "local")]
    pub(crate) hardware: String,
    #[arg(long)]
    parallelism: Option<usize>,
    /// Seal the initial repair-loop revision with a successful check before testing.
    #[arg(long)]
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    prime_check: bool,
    /// Run only the first failed test and this many unchanged retries (repair-loop).
    #[arg(long, value_parser = clap::value_parser!(u16).range(1..=5000))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    retries: Option<u16>,
    /// Divide 96 fixed score assertions into 4 or 96 tests in a retry session.
    #[arg(long)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    test_groups: Option<usize>,
    /// Arithmetic modules reading the reordered enum in the 96-module grouped fixture.
    #[arg(long, value_parser=clap::value_parser!(u16).range(1..=96))]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    enum_users: Option<u16>,
    /// Capture Blood query profiling on stderr in a separate instrumented run.
    #[arg(long)]
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) query_profile: bool,
    #[arg(long, default_value_t = 2048)]
    max_disk: u64,
    #[arg(long, default_value_t = 4096)]
    max_memory: u64,
    #[arg(long, default_value_t = 900)]
    max_runtime: u64,
    #[arg(long, default_value_t = 10000)]
    max_files: usize,
    #[arg(long, default_value_t = 1500)]
    max_modules: usize,
    #[arg(long, default_value_t = 12000)]
    max_edges: usize,
    #[arg(long)]
    dry_run: bool,
    #[arg(long)]
    run_id: Option<String>,
}
fn strings(v: &V) -> Vec<&str> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_str().unwrap())
        .collect()
}
fn available_disk() -> Option<u64> {
    let dir = std::env::temp_dir();
    let out = std::process::Command::new("df")
        .arg("-Pk")
        .arg(dir)
        .output()
        .ok()?;
    String::from_utf8(out.stdout)
        .ok()?
        .lines()
        .last()?
        .split_whitespace()
        .nth(3)?
        .parse::<u64>()
        .ok()?
        .checked_mul(1024)
}
fn plan(a: &mut Args) -> Result<V> {
    let reg = registry()?;
    let o = &a.pressure;
    let disk = available_disk();
    ensure!(
        o.modules.is_none() || o.project_size.is_none(),
        "choose either --modules or --project-size"
    );
    ensure!(
        matches!(
            o.target.as_str(),
            "leaf" | "root" | "hub" | "middle" | "random" | "low"
        ) || o
            .target
            .trim_end_matches('%')
            .parse::<u32>()
            .is_ok_and(|n| n <= 100),
        "invalid target"
    );
    ensure!(
        o.edit.is_none() || o.experiment.is_none(),
        "choose either --edit or --experiment"
    );
    let profile = reg["profiles"][&o.profile]
        .as_array()
        .context("unknown profile")?;
    let default = |i: usize| profile[i].as_u64().unwrap() as usize;
    if !std::env::args().any(|s| s == "--iterations" || s.starts_with("--iterations="))
        && o.run_id.is_none()
    {
        a.iterations = default(2) as u32
    }
    if !std::env::args().any(|s| s == "--warmup" || s.starts_with("--warmup="))
        && o.run_id.is_none()
    {
        a.warmup = default(3) as u32
    }
    let n = if let Some(size) = &o.project_size {
        reg["sizes"][size].as_u64().context("unknown size")? as usize
    } else {
        o.modules.unwrap_or(default(0))
    };
    let f = o.functions.unwrap_or(if o.project_size.is_some() {
        17
    } else {
        default(1)
    });
    let length = o.edits.unwrap_or(default(4));
    ensure!(
        o.hardware.len() <= 40
            && o.hardware
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-'),
        "use a logical hardware profile"
    );
    ensure!(
        (3..=25000).contains(&n)
            && (1..=512).contains(&f)
            && (1..=5000).contains(&length)
            && o.parallelism.is_none_or(|p| p > 0 && p <= 256)
            && a.iterations <= 1000
            && a.warmup <= 100,
        "invalid dimensions"
    );
    ensure!(
        n <= o.max_modules
            && n + 3 <= o.max_files
            && o.max_runtime > 0
            && o.max_disk > 0
            && o.max_memory > 0,
        "resource limits"
    );
    ensure!(
        n <= 2000 || o.profile == "extreme" || a.word(1) == "plan",
        "select extreme explicitly"
    );
    let langs = a
        .language
        .as_deref()
        .map_or_else(|| strings(&reg["languages"]), |l| vec![l]);
    ensure!(
        !o.query_profile || langs == ["blood"],
        "profiling requires --language blood"
    );
    let exp = o.experiment.as_deref().unwrap_or("all");
    ensure!(
        exp == "all" || strings(&reg["experiments"]).contains(&exp),
        "unknown experiment"
    );
    if matches!(exp, "enum-docs" | "repair-loop") || o.edit.as_deref() == Some("E26") {
        ensure!(
            langs == ["blood"]
                && o.topology.as_deref().unwrap_or("heart") == "heart"
                && o.target == "hub",
            "enum workload requires --language blood and the heart hub"
        );
    }
    ensure!(
        !o.prime_check || exp == "repair-loop",
        "--prime-check requires --experiment repair-loop"
    );
    ensure!(
        o.retries.is_none() || exp == "repair-loop",
        "--retries requires --experiment repair-loop"
    );
    ensure!(
        o.enum_users.is_none() || (n == 96 && o.test_groups == Some(96)),
        "--enum-users requires --modules 96 --test-groups 96"
    );
    if let Some(groups) = o.test_groups {
        ensure!(
            o.retries.is_some() && matches!(groups, 4 | 96) && matches!(n, 4 | 96),
            "--test-groups requires --retries and 4 or 96 modules and groups"
        );
    }
    if exp == "repair-loop" {
        ensure!(
            o.edit.is_none() && o.edits.is_none(),
            "repair-loop has fixed edit sequences"
        );
    }
    let session = reg["sessions"].get(&o.session).context("unknown session")?;
    if let Some(period) = o.reset_every {
        ensure!(
            period > 0 && matches!(exp, "stress-test" | "cost") && o.edit.is_none(),
            "reset interval requires a stress or cost session"
        );
    }
    let key = o.topology.as_deref().unwrap_or("heart");
    let mut jobs = vec![];
    let mut add = |t: &str, size: usize, kind: &str, edits: Vec<&str>| -> Result<()> {
        ensure!(strings(&reg["topologies"]).contains(&t), "unknown topology");
        let g = edges(t, size, a.seed)?;
        let count: usize = g.iter().map(Vec::len).sum();
        ensure!(
            size <= 25000
                && size + usize::from(edits.contains(&"E11")) <= o.max_modules
                && size + 3 + usize::from(edits.contains(&"E11")) <= o.max_files
                && count
                    + if edits.contains(&"E11") {
                        edges(t, size + 1, a.seed)?[size].len()
                    } else {
                        0
                    }
                    <= o.max_edges,
            "graph limit exceeded"
        );
        let bytes =
            size * (900 + 150 * f) + count * 180 + if o.test_groups.is_some() { 16384 } else { 0 };
        ensure!(
            (bytes as u64) < o.max_disk.saturating_mul(1048576)
                && bytes as u64 * 5 < o.max_memory.saturating_mul(1048576),
            "source budget exceeded"
        );
        ensure!(
            a.word(1) == "plan"
                || o.dry_run
                || disk.is_none_or(|d| d > bytes as u64 * 5 + 104857600),
            "insufficient temporary space"
        );
        ensure!(
            size <= 2000 || o.profile == "extreme" || a.word(1) == "plan" || o.dry_run,
            "select extreme for this scale"
        );
        let invocations: usize = if kind == "generate" {
            0
        } else {
            langs
                .iter()
                .map(|l| measure::count(kind, &edits, l, o.prime_check))
                .sum()
        };
        jobs.push(json!({"kind":kind,"modules":size,"functions":f,"topology":t,"edges":count,"estimated_source_bytes":bytes,"source_files":size+2,"edits":edits,"commands_per_pair":invocations}));
        Ok(())
    };
    if let Some(e) = &o.edit {
        ensure!(
            matches!(
                e.as_str(),
                "E00"
                    | "E01"
                    | "E02"
                    | "E03"
                    | "E04"
                    | "E05"
                    | "E06"
                    | "E07"
                    | "E08"
                    | "E09"
                    | "E10"
                    | "E11"
                    | "E12"
                    | "E13"
                    | "E14"
                    | "E15"
                    | "E17"
                    | "E18"
                    | "E19"
                    | "E20"
                    | "E21"
                    | "E22"
                    | "E23"
                    | "E24"
                    | "E25"
                    | "E26"
                    | "unknown"
                    | "arity"
                    | "mutant"
            ),
            "unsupported standalone edit (E16 follows E15)"
        );
        add(key, n, "isolated", vec![e])?;
    } else if a.word(1) == "generate" {
        add(key, n, "generate", vec![])?
    } else {
        let want = |s| exp == "all" || exp == s;
        // Opt-in: this intervention is specific to the Blood driver.
        if exp == "enum-docs" {
            add(key, n, "enum-docs", vec!["E26"; length])?
        }
        if let Some(retries) = o.retries {
            add(
                key,
                n,
                "repair-retries",
                vec!["reverse"; usize::from(retries) + 1],
            )?;
        } else if exp == "repair-loop" {
            add(key, n, "repair-developer", vec!["reverse"; 3])?;
            add(key, n, "repair-defensive", vec!["reverse"; 4])?;
            add(
                key,
                n,
                "repair-agent",
                vec!["reverse", "wrong-fix", "fixed"],
            )?;
            add(key, n, "repair-control", vec!["fixed"; 3])?;
        }
        if want("baseline") {
            add(key, n, "baseline", vec![])?
        }
        if want("paper-cut") {
            for e in ["E01", "E02", "E03", "E04", "E05", "E06", "E07"] {
                add(key, n, "paper-cut", vec![e])?
            }
        }
        if want("comments") {
            for e in ["E21", "E04"] {
                add(key, n, "comments", vec![e])?
            }
        }
        if want("revisions") {
            for edit in REVISIONS {
                add(key, n, "revisions", vec![edit])?
            }
        }
        if want("surgery") {
            for e in ["E08", "E09", "E10", "E11", "E12", "E17"] {
                add(key, n, "surgery", vec![e])?
            }
        }
        if want("hypertension") {
            for size in [n, n * 2, n * 4] {
                add(key, size, "hypertension", vec!["E06", "E09"])?
            }
        }
        if want("topology") {
            for t in strings(&reg["topologies"]) {
                if o.topology.is_none() || t == key {
                    add(t, n, "topology", vec!["E06", "E09"])?
                }
            }
        }
        if want("stress-test") || exp == "cost" {
            add(
                key,
                n,
                "stress-test",
                strings(session).into_iter().cycle().take(length).collect(),
            )?
        }
        if want("cache") {
            add(
                key,
                n,
                "cache",
                vec!["E20", "E00", "E20", "E00", "E09", "E00"],
            )?
        }
        if want("triage") {
            for e in ["E06", "E13", "E14", "mutant"] {
                add(key, n, "triage", vec![e])?
            }
        }
        if want("diagnostics") {
            add(
                key,
                n,
                "diagnostics",
                vec!["E15", "unknown", "arity", "E16"],
            )?
        }
        if want("recovery") {
            add(key, n, "recovery", vec!["E15", "E15", "E16", "E00"])?
        }
        if want("soft-serve") {
            add(key, n, "soft-serve", vec!["regression"])?
        }
    }
    let total = jobs
        .iter()
        .map(|j| j["commands_per_pair"].as_u64().unwrap())
        .sum::<u64>()
        * u64::from(a.iterations + a.warmup);
    Ok(
        json!({"study":"BW-002","schema":1,"profile":o.profile,"languages":langs,"iterations":a.iterations,"warmup":a.warmup,"seed":a.seed,"temporary_free_bytes":disk,"planned_processes":total,"jobs":jobs,"limits":o}),
    )
}
fn make_model(j: &V, seed: u64) -> Result<Model> {
    Model::new(
        j["topology"].as_str().unwrap(),
        j["modules"].as_u64().unwrap() as usize,
        j["functions"].as_u64().unwrap() as usize,
        seed,
    )
}
fn generated(a: &Args) -> PathBuf {
    a.output.join("pressure-generated")
}
fn generate(a: &Args, p: &V) -> Result<()> {
    let m = make_model(&p["jobs"][0], a.seed)?;
    let target = m.target(&a.pressure.target)?;
    let base = generated(a);
    fs::create_dir_all(&a.output)?;
    fs::create_dir(&base).context("output exists, select another --output or clean")?;
    fs::write(base.join(".owner"), "BW-002-v1")?;
    write(base.join("model.json"), &json!(m))?;
    fs::write(base.join("graph.dot"), m.dot())?;
    for l in strings(&p["languages"]) {
        let (files, mut info) = m.render_grouped(
            l,
            if a.pressure.experiment.as_deref() == Some("repair-loop") {
                "ordered"
            } else {
                a.pressure.edit.as_deref().unwrap_or("E00")
            },
            target,
            1,
            a.pressure.test_groups,
            a.pressure.enum_users,
        )?;
        apply(&base.join(l), &Files::new(), &files)?;
        info["hashes"] = json!(hashes(&files));
        info["manifest_hash"] = json!(hash(serde_json::to_vec(&m)?));
        write(base.join(format!("{l}.json")), &info)?;
    }
    println!("{}", json!({"generated":base}));
    Ok(())
}
pub fn dispatch(mut a: Args) -> Result<bool> {
    ensure!(a.word(2) == "BW-002", "expected study ACTION BW-002");
    if let Some(file) = a.pressure.manifest.take() {
        ensure!(
            matches!(a.word(1), "generate" | "plan" | "run"),
            "manifest only applies to planning, generation or measurement"
        );
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Input {
            schema: u8,
            modules: usize,
            functions: usize,
            topology: String,
            seed: u64,
        }
        let input: Input = serde_json::from_value(read(file)?)?;
        ensure!(input.schema == 1, "unsupported manifest");
        a.pressure.modules = Some(input.modules);
        a.pressure.functions = Some(input.functions);
        a.pressure.topology = Some(input.topology);
        a.seed = input.seed;
    }
    match a.word(1) {
        "show" => {
            println!("{}", serde_json::to_string_pretty(&registry()?)?);
            return Ok(true);
        }
        "clean" => {
            let b = generated(&a);
            if b.exists() {
                ensure!(
                    !b.is_symlink()
                        && !b.join(".owner").is_symlink()
                        && fs::read_to_string(b.join(".owner"))? == "BW-002-v1",
                    "unowned path"
                );
                println!("{}", json!({"remove":b,"dry_run":a.pressure.dry_run}));
                if !a.pressure.dry_run {
                    fs::remove_dir_all(b)?
                }
            }
            return Ok(true);
        }
        "report" | "export" | "compare" | "reproduce" => {
            let doc = report::saved(&a)?;
            if a.word(1) != "reproduce" {
                return report::display_study(&a, &doc);
            }
            let id = doc["metadata"]["id"].as_str().unwrap().to_owned();
            let out = a.output.clone();
            let dry = a.pressure.dry_run;
            a = serde_json::from_value(doc["metadata"]["config"].clone())?;
            a.output = out;
            a.pressure.dry_run = dry;
            a.pressure.run_id = Some(id);
            ensure!(
                a.word(0) == "study" && a.word(1) == "run" && a.timeout > 0 && a.iterations > 0,
                "invalid replay"
            );
        }
        "plan" | "generate" | "run" => (),
        _ => bail!("unknown study action"),
    }
    let p = plan(&mut a)?;
    if a.word(1) == "plan" || a.pressure.dry_run {
        println!("{}", serde_json::to_string_pretty(&p)?);
        return Ok(true);
    }
    if a.word(1) == "generate" {
        generate(&a, &p)?;
        return Ok(true);
    }
    let mut r = Run::new(&a)?;
    write(r.dir.join("plan.json"), &p)?;
    for file in ["claims.json", "HYPOTHESES.md", "METHODOLOGY.md"] {
        fs::copy(format!("{ROOT}/{file}"), r.dir.join(file))?;
    }
    if p["jobs"]
        .as_array()
        .unwrap()
        .iter()
        .any(|j| j["kind"] == "revisions")
    {
        fs::copy(format!("{ROOT}/REVISIONS.md"), r.dir.join("REVISIONS.md"))?;
    }
    if let Err(e) = measure::run(&a, &p, &mut r) {
        r.note(
            "pressure",
            "infrastructure_error",
            json!(clean(&format!("{e:#}"))),
        )
    }
    let ok = r.finish(&a)?;
    println!("{}", r.answer);
    Ok(ok)
}
