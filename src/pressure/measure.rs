use super::*;
use std::collections::HashSet;
use std::os::unix::fs::MetadataExt;
#[derive(Default, Serialize)]
struct Storage {
    files: u64,
    apparent_bytes: u64,
    allocated_bytes: u64,
}
fn storage(root: &Path) -> Result<Storage> {
    let mut seen = HashSet::new();
    let mut todo = vec![root.to_owned()];
    let mut s = Storage::default();
    while let Some(dir) = todo.pop() {
        for entry in fs::read_dir(dir)? {
            let p = entry?.path();
            let m = p.symlink_metadata()?;
            if m.is_dir() {
                todo.push(p)
            } else if m.is_file() {
                s.files += 1;
                s.apparent_bytes += m.len();
                if seen.insert((m.dev(), m.ino())) {
                    s.allocated_bytes += m.blocks() * 512
                }
            }
        }
    }
    Ok(s)
}
#[derive(Clone, Copy)]
struct Step<'a> {
    index: usize,
    edit: &'a str,
    op: &'static str,
    cache: &'static str,
}
fn steps<'a>(kind: &str, edits: &[&'a str], lang: &str, prime_check: bool) -> Vec<Step<'a>> {
    let mut seq = vec![];
    let mut add = |index, edit, op, cache| {
        seq.push(Step {
            index,
            edit,
            op,
            cache,
        })
    };
    if kind.starts_with("repair-") {
        if prime_check {
            add(0, "ordered", "check", "session");
        }
        add(0, "ordered", "test", "session");
        for (i, &edit) in edits.iter().enumerate() {
            let op = if i == 0 && kind == "repair-defensive" {
                "check"
            } else {
                "test"
            };
            add(i + 1, edit, op, "session");
        }
        return seq;
    }
    if kind == "soft-serve" {
        for (i, e) in ["E00", "regression"].into_iter().enumerate() {
            add(i, e, "check", "session");
            add(i, e, "test", "session");
            add(i, e, "debug", "session");
            add(i, e, "execute", "session")
        }
        return seq;
    }
    if edits == ["E19"] {
        for (i, e, op) in [(0, "E00", "debug"), (1, "E19", "release")] {
            add(i, e, op, "config");
            add(i, e, "execute", "config");
        }
        return seq;
    }
    if kind == "baseline" {
        add(0, "E00", "startup", "version")
    }
    for op in ["debug", "execute"] {
        add(0, "E00", op, "validation")
    }
    for op in ["cold", "noop"] {
        add(0, "E00", op, "session")
    }
    if kind == "baseline" {
        add(0, "E00", "warm", "session");
        for (op, c) in [("debug", "dev"), ("release", "release")] {
            add(0, "E00", op, c);
            add(0, "E00", "execute", c);
            add(1, "E00", op, c);
            add(1, "E00", "execute", c)
        }
        if lang == "rust" {
            add(0, "E00", "test-compile", "compile")
        }
    }
    if matches!(
        kind,
        "baseline" | "triage" | "surgery" | "hypertension" | "recovery" | "stress-test"
    ) {
        add(0, "E00", "test", "tests");
        if kind == "baseline" {
            add(1, "E00", "test", "tests")
        }
    }
    if matches!(kind, "surgery" | "hypertension") {
        add(0, "E00", "debug", "dev")
    }
    for (i, &e) in edits.iter().enumerate() {
        let mut step = |op, c| add(i + 1, e, op, c);
        if matches!(e, "E15" | "arity" | "unknown") {
            step("diagnostic", "session");
            continue;
        }
        step("check", "session");
        if matches!(kind, "surgery" | "hypertension") {
            step("debug", "dev");
            if lang == "rust" {
                step("test-compile", "tests")
            }
        }
        if matches!(kind, "triage" | "surgery" | "hypertension" | "recovery")
            || matches!(e, "E13" | "E14" | "mutant" | "E16")
        {
            step("test", "tests");
            if kind == "triage" || e == "mutant" {
                step("test", "oracle")
            }
        }
        if e != "mutant" {
            step("debug", "validation");
            step("execute", "validation")
        }
    }
    seq
}
pub fn count(kind: &str, edits: &[&str], lang: &str, prime_check: bool) -> usize {
    steps(kind, edits, lang, prime_check).len()
}

fn soft(lang: &str, regression: bool) -> Result<Files> {
    let mut files = Files::new();
    if lang == "blood" {
        let mut main = fs::read_to_string("workloads/icecream/blood/main.blood")?;
        if regression {
            main += "\ntest \"failure precedes completion\" { assert priority(\"fail\") < priority(\"complete\") }\n"
        }
        files.insert("main.blood".into(), main);
        files.insert(
            "package.blood".into(),
            fs::read_to_string("workloads/icecream/blood/package.blood")?,
        );
    } else {
        let src = fs::read_to_string("src/ice.rs")?;
        let core = src
            .split_once("use std::cmp::Reverse;")
            .context("scheduler start")?
            .1
            .split_once("pub fn validate")
            .context("scheduler end")?
            .0;
        let mut main = format!(
            "use std::collections::BTreeMap;\nuse anyhow::{{Result,ensure}};\nuse serde::{{Deserialize,Serialize}};\nuse std::cmp::Reverse;{core}"
        );
        main += r##"
fn main() {
 let s=Scenario::parse(&std::fs::read("case.json").unwrap()).unwrap();
 println!("{}",serde_json::to_string(&schedule(&s)).unwrap());
}
#[test]
fn deadline(){
 let s=Scenario::parse(br#"{"version":1,"name":"tie","drones":1,"max_attempts":1,"timeout_ms":3,"until_ms":5,"max_events":10,"events":[{"at_ms":0,"kind":"submit","id":4,"value":3}]}"#).unwrap();
 let h=schedule(&s);
 assert_eq!(h.trace[2].outcome,"delivered");
 assert_eq!(h.trace[3].outcome,"stale");
}
"##;
        if regression {
            main += "\n#[test] fn priority(){assert!(rank(&event(0,\"fail\",1,0))<rank(&event(0,\"complete\",1,0)));}\n"
        }
        files.insert("main.rs".into(), main);
        files.insert("Cargo.lock".into(), fs::read_to_string("Cargo.lock")?);
        files.insert(
            "Cargo.toml".into(),
            fs::read_to_string("Cargo.toml")? + "\n[[bin]]\nname=\"probe\"\npath=\"main.rs\"\n",
        );
    }
    files.insert(
        "case.json".into(),
        fs::read_to_string(ice::fixtures()?[16].clone())?,
    );
    Ok(files)
}
fn argv(
    lang: &str,
    step: Step,
    cache: &Path,
    parallel: Option<usize>,
    is_soft: bool,
) -> Vec<String> {
    let rust = lang == "rust";
    let op = step.op;
    let mut args = if rust {
        match op {
            "startup" => "cargo --version",
            "test" => "cargo test --offline",
            "test-compile" => "cargo test --offline --no-run",
            "debug" => "cargo build --offline",
            "release" => "cargo build --offline --release",
            "execute" => {
                return vec![
                    cache
                        .join(if step.cache == "release" || step.edit == "E19" {
                            "target/release/probe"
                        } else {
                            "target/debug/probe"
                        })
                        .display()
                        .to_string(),
                ];
            }
            _ => "cargo check --offline --message-format=json",
        }
    } else {
        match op {
            "startup" => "blood --version",
            "test" => "blood --json test",
            "debug" => "blood build --dev -o app",
            "release" => "blood build --release -o app",
            "execute" if is_soft => "./app case.json",
            "execute" => "./app",
            _ => "blood --json check",
        }
    }
    .split_whitespace()
    .map(str::to_owned)
    .collect::<Vec<_>>();
    if rust
        && op != "startup"
        && let Some(n) = parallel
    {
        args.push(format!("-j{n}"))
    }
    args
}
fn verdict(row: &mut V, lang: &str, s: Step, info: &V, soft: bool) -> Result<bool> {
    let rust = lang == "rust";
    let v = parsed(row);
    let text = row["stdout"].as_str().unwrap_or("").to_owned();
    let ok = row["exit"] == 0;
    let expected = info["tests"].as_u64().unwrap();
    if !rust && v["rechecked"].is_number() {
        row["rechecked_definitions"] = v["rechecked"].clone()
    }
    match s.op {
        "diagnostic" => {
            let (rc, bc) = match s.edit {
                "unknown" => ("E0425", "unbound_name"),
                "arity" => ("E0061", "argument_arity_mismatch"),
                _ => ("E0308", "type_mismatch"),
            };
            let code = if rust { rc } else { bc };
            let messages = text
                .lines()
                .filter_map(|l| serde_json::from_str::<V>(l).ok())
                .filter(|j| j["message"]["level"] == "error")
                .collect::<Vec<_>>();
            let relevant = if rust {
                row["exit"] == 101 && messages.iter().any(|j| j["message"]["code"]["code"] == rc)
            } else {
                row["exit"] == 1
                    && v["ok"] == false
                    && v["diagnostics"][0]
                        .as_str()
                        .is_some_and(|d| d.contains(&format!("rejected {bc}:")))
            };
            row["diagnostic"] = json!({"expected_code":code,"matched":relevant,"errors":if rust{messages.len()}else{v["diagnostics"].as_array().map_or(0,Vec::len)},"output_bytes":text.len()+row["stderr"].as_str().unwrap_or("").len(),"first_relevant_ns":if relevant{row["diagnostic_token_ns"].clone()}else{V::Null}});
            Ok(relevant)
        }
        "test" => {
            let (passed, failed, executed, cached) = if rust {
                let count = |s: &str| {
                    text.lines()
                        .filter(|l| l.starts_with("test ") && l.ends_with(s))
                        .count() as u64
                };
                let p = count(" ... ok");
                let f = count(" ... FAILED");
                (p, f, p + f, 0)
            } else {
                let n = |k: &str| v[k].as_u64().unwrap_or(0);
                (n("passed"), n("failed"), n("executed"), n("cached"))
            };
            row["tests"] = json!({"eligible":expected,"passed":passed,"failed":failed,"executed":executed,"cached":cached});
            let mut outcomes = BTreeMap::new();
            if rust {
                for line in text.lines() {
                    if let Some((name, outcome)) = line
                        .strip_prefix("test ")
                        .and_then(|l| l.split_once(" ... "))
                        && matches!(outcome, "ok" | "FAILED")
                    {
                        outcomes.insert(name, outcome == "ok");
                    }
                }
            } else if let Some(cases) = v["choices"].as_array() {
                for case in cases {
                    if let Some(name) = case["name"].as_str() {
                        outcomes.insert(name, case["observation"]["stop"] == "Complete");
                    }
                }
            }
            row["tests"]["outcomes"] = json!(outcomes);
            if matches!(s.edit, "ordered" | "reverse" | "wrong-fix" | "fixed") {
                let broken = matches!(s.edit, "reverse" | "wrong-fix");
                let Some(cases) = v["choices"].as_array() else {
                    return Ok(false);
                };
                let named = "probe.m0.fixed priority";
                let mut good = cases.len() as u64 == expected
                    && outcomes.len() as u64 == expected
                    && outcomes.get(named) == Some(&!broken)
                    && (0..expected - 1).all(|i| {
                        let name = if info["test_groups"].is_number() {
                            format!("probe.batch{i}")
                        } else {
                            format!("probe.m{i}.case{i}_0")
                        };
                        outcomes.get(name.as_str()) == Some(&true)
                    })
                    && executed + cached == expected
                    && passed + failed == expected
                    && failed == u64::from(broken)
                    && row["exit"] == u64::from(broken)
                    && v["ok"] == !broken
                    && cases.iter().filter(|x| x["cached"] == true).count() as u64 == cached;
                if broken {
                    good &= cases.iter().any(|x| {
                        x["name"] == named
                            && x["observation"]["stop"] == "Failed"
                            && x["observation"]["detail"]
                                .as_str()
                                .is_some_and(|d| d.contains("assert failed") && d.contains(named))
                    });
                }
                row["tests"]["priority_cached"] = cases
                    .iter()
                    .find(|x| x["name"] == named)
                    .map_or(V::Null, |x| x["cached"].clone());
                return Ok(good);
            }
            let mutant = s.edit == "mutant";
            let fails = if rust {
                text.contains("assertion") && row["exit"] == 101
            } else {
                row["exit"] == 1
                    && v["choices"]
                        .as_array()
                        .is_some_and(|c| c.iter().any(|x| x["observation"]["stop"] == "Failed"))
            };
            Ok(outcomes.len() as u64 == expected
                && executed + cached == expected
                && passed + failed == expected
                && if mutant {
                    fails && failed > 0
                } else {
                    ok && failed == 0
                })
        }
        "execute" if soft => {
            let scenario = ice::Scenario::parse(&fs::read(&ice::fixtures()?[16])?)?;
            Ok(ok
                && serde_json::from_str::<ice::History>(&text)
                    .is_ok_and(|h| ice::validate(&scenario, &h).is_ok()))
        }
        "execute" => Ok(ok && text.trim().parse::<u64>().ok() == info["expected"].as_u64()),
        "cold" | "warm" | "noop" | "check" => Ok(ok && (rust || v["ok"] == true)),
        _ => Ok(ok),
    }
}
fn trial(a: &Args, r: &mut Run, j: &V, lang: &str, pair: &str, start: Instant) -> Result<()> {
    let tmp = tempfile::tempdir_in(r.tmp.path())?;
    let root = tmp.path();
    let kind = j["kind"].as_str().unwrap();
    let real = kind == "soft-serve";
    let m = make_model(j, a.seed)?;
    let target = m.target(&a.pressure.target)?;
    let model = if real {
        json!({"workload":"BW-001","scenario":17})
    } else {
        json!(m)
    };
    let key = hash(serde_json::to_vec(&model)?);
    let meta = r.dir.join(&key);
    if !meta.exists() {
        fs::create_dir(&meta)?;
        write(meta.join("model.json"), &model)?;
        if !real {
            fs::write(meta.join("graph.dot"), m.dot())?
        }
    }
    let mut states = BTreeMap::<String, Files>::new();
    let mut last = Files::new();
    let mut last_revision = String::new();
    let mut revision = String::new();
    let mut changes = json!({});
    let mut prev = None;
    let mut info = V::Null;
    let mut inc = V::Null;
    let mut current = Files::new();
    let mut caches = BTreeMap::new();
    let mut cumulative = 0u64;
    for step in steps(kind, &strings(&j["edits"]), lang, a.pressure.prime_check) {
        let Step {
            index,
            edit,
            op,
            cache,
        } = step;
        let remaining = a
            .pressure
            .max_runtime
            .saturating_sub(start.elapsed().as_secs());
        ensure!(remaining > 0, "runtime budget exhausted");
        r.timeout = a.timeout.min(remaining);
        if prev != Some((index, edit)) {
            let round = if kind == "stress-test" { index } else { 1 };
            (current, info) = if real {
                let f = soft(lang, index > 0)?;
                let lines: usize = f.values().map(|s| s.lines().count()).sum();
                (
                    f,
                    json!({"workload":"soft-serve","tests":1+index,"source_lines_including_manifest":lines}),
                )
            } else if j["edits"][0] == "E26" {
                m.render(lang, "E26", target, index)?
            } else if index == 0
                && let Some(id) = j["edits"][0].as_str().filter(|e| REVISIONS.contains(e))
            {
                m.render(lang, id, target, 0)?
            } else {
                let revision_edit = if index == 0 && j["edits"][0] == "E18" {
                    "generic-control"
                } else {
                    edit
                };
                m.render_grouped(
                    lang,
                    revision_edit,
                    target,
                    round,
                    a.pressure.test_groups,
                    a.pressure.enum_users,
                )?
            };
            let h = hashes(&current);
            last_revision = revision;
            revision = hash(serde_json::to_vec(&h)?);
            let snapshot = meta.join(format!("{lang}-{revision}.json"));
            if !snapshot.exists() {
                write(snapshot, &json!({"files":h,"metrics":info}))?
            }
            changes = json!({});
            for k in last.keys().chain(h.keys()) {
                if last.get(k) != h.get(k) {
                    changes[k] = json!({"before":last.get(k),"after":h.get(k)})
                }
            }
            last = h;
            prev = Some((index, edit));
        }
        let dir = root.join(format!("project-{cache}"));
        let cache_dir = root.join(format!("store-{cache}"));
        let reset = cache == "session"
            && index > 0
            && a.pressure
                .reset_every
                .is_some_and(|k| index.is_multiple_of(k));
        if reset {
            ensure!(!cache_dir.is_symlink(), "invalid trial store");
            fs::remove_dir_all(&cache_dir)?;
        }
        let state = states.entry(cache.into()).or_default();
        apply(&dir, state, &current)?;
        state.clone_from(&current);
        if edit == "E01" && op == "check" {
            let file = format!("m{target}.{}", if lang == "rust" { "rs" } else { "blood" });
            let handle = fs::File::open(dir.join(&file))?;
            let before = handle.metadata()?.modified()?;
            handle.set_modified(std::time::SystemTime::now())?;
            changes[&file] = json!({"before":last[&file],"after":last[&file],"mtime_changed":handle.metadata()?.modified()?!=before});
        }
        let args = argv(lang, step, &cache_dir, a.pressure.parallelism, real);
        let name = format!(
            "{kind}/{}/{}/{lang}/{index}-{edit}-{cache}-{op}",
            m.topology, m.modules
        );
        // Baselines already contain different comments and visibility.
        let name = if index == 0
            && let Some(arm) = j["edits"][0].as_str().filter(|e| REVISIONS.contains(e))
        {
            format!("{name}-{arm}")
        } else {
            name
        };
        let mut row = r.exec(
            &name,
            &dir,
            &args.iter().map(String::as_str).collect::<Vec<_>>(),
            &cache_dir,
        )?;
        let mut valid = verdict(&mut row, lang, step, &info, real)?;
        if op == "test" && cache == "tests" {
            inc = row["tests"].clone()
        }
        if cache == "oracle" {
            let same = inc["outcomes"] == row["tests"]["outcomes"]
                && inc["failed"] == row["tests"]["failed"]
                && inc["passed"] == row["tests"]["passed"]
                && row["tests"]["cached"] == 0;
            row["matches_incremental"] = json!(same);
            valid &= same;
        }
        if valid && row["exit"] != 0 {
            row["expected_failure"] = json!(true);
            row["status"] = json!("passed")
        }
        check(&mut row, valid);
        let metrics = storage(root)?;
        let disk = if cache_dir.is_dir() {
            storage(&cache_dir)?
        } else {
            Storage::default()
        };
        let prior = caches.insert(cache, disk.allocated_bytes).unwrap_or(0);
        let exceeded = metrics.allocated_bytes > a.pressure.max_disk.saturating_mul(1048576)
            || metrics.files > a.pressure.max_files as u64
            || row["peak_rss_bytes"].as_u64().unwrap_or(0)
                > a.pressure.max_memory.saturating_mul(1048576);
        let mode = if reset {
            "reset"
        } else if cache == "validation" || cache == "oracle" {
            cache
        } else if index == 0 && op != "noop" && op != "warm" && prior == 0 {
            "cold"
        } else if kind.starts_with("repair-") && revision == last_revision {
            "unchanged"
        } else if edit == "E00" && index > 0 && kind == "cache" {
            "return"
        } else if edit == "E00" {
            "unchanged"
        } else {
            "incremental"
        };
        if index > 0 && !matches!(cache, "oracle" | "validation") {
            cumulative += row["elapsed_ns"].as_u64().unwrap_or(0)
        }
        if op == "test" && !real && index > 0 && kind == "triage" {
            let affected = if matches!(edit, "E13" | "E14") {
                1
            } else {
                1 + m.edges.iter().filter(|deps| deps.contains(&target)).count()
            };
            row["potentially_affected_tests"] = json!(affected);
        }
        let details = json!({"schema":1,"cache_reset":reset,"cumulative_feedback_ns":cumulative,"run":r.answer["id"],"study":"BW-002","pair":pair,"kind":kind,"language":lang,"operation":op,"cache":cache,"cache_mode":mode,"step":index,"edit":edit,"target":if real{None}else{Some(target)},"potentially_affected_modules":if !real&&index>0&&(!kind.starts_with("repair-")||revision!=last_revision)&&!matches!(edit,"E00"|"E11"|"E12"){Some(1+m.dependents[target])}else{None},"workload":key,"topology":model["topology"],"metrics":info,"changes":changes,"revision":revision,"before":last_revision,"storage":disk,"cache_growth_bytes":disk.allocated_bytes as i64-prior as i64,"workspace":metrics,"limit_exceeded":exceeded});
        row.as_object_mut()
            .unwrap()
            .extend(details.as_object().unwrap().clone());
        let stop = row["status"] != "passed";
        r.push(row);
        ensure!(!exceeded, "resource limit crossed, stopped after command");
        if stop {
            break;
        }
    }
    Ok(())
}
fn revision_order(iteration: u32, warmup: u32) -> [usize; 4] {
    let block = iteration.wrapping_sub(warmup) as usize % 4;
    [0, 1, 3, 2].map(|offset| (offset + block) % 4)
}

#[test]
fn revision_order_balances_position_and_predecessor() {
    let mut positions = HashSet::new();
    let mut predecessors = HashSet::new();
    for iteration in 1..=4 {
        let order = revision_order(iteration, 1);
        positions.extend(order.into_iter().enumerate());
        for adjacent in order.windows(2) {
            assert_ne!(adjacent[0], adjacent[1]);
            predecessors.insert((adjacent[0], adjacent[1]));
        }
    }
    assert_eq!(positions.len(), 16);
    assert_eq!(predecessors.len(), 12);
}

pub fn run(a: &Args, p: &V, r: &mut Run) -> Result<()> {
    let start = Instant::now();
    let mut langs = strings(&p["languages"]);
    let env = read(r.dir.join("environment.json"))?;
    let mut rng = a.seed;
    for iteration in 0..a.warmup + a.iterations {
        r.trial = Some(("BW-002".into(), iteration, iteration < a.warmup));
        let mut jobs: Vec<_> = p["jobs"].as_array().unwrap().iter().enumerate().collect();
        // Keep pair IDs stable while counterbalancing which comment goes first.
        if (iteration + a.warmup) % 2 == 1 {
            let positions: Vec<_> = jobs
                .iter()
                .filter(|(_, j)| j["kind"] == "comments")
                .map(|(i, _)| *i)
                .collect();
            if let [i, j] = positions[..] {
                jobs.swap(i, j);
            }
        }
        // Balanced Latin square. Every condition occupies each position once
        // and follows every other condition once per four measured blocks.
        if let Some(first) = jobs
            .iter()
            .position(|(_, j)| j["kind"] == "revisions" || j["kind"] == "repair-developer")
        {
            let order = revision_order(iteration, a.warmup).map(|offset| jobs[first + offset]);
            jobs[first..first + 4].copy_from_slice(&order);
        }
        for (idx, j) in jobs {
            let pair = format!("{iteration}-{idx}");
            rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
            if rng >> 63 != 0 {
                langs.reverse()
            }
            for &lang in &langs {
                if lang == "blood" && !r.blood_ready() {
                    r.note("blood", "blocked", json!("Blood 0.0.23 required"));
                    continue;
                }
                let estimate = j["estimated_source_bytes"].as_u64().unwrap();
                ensure!(
                    env["disk_free_kib"]
                        .as_u64()
                        .is_none_or(|k| k * 1024 > estimate + 104857600),
                    "insufficient disk"
                );
                trial(a, r, j, lang, &pair, start)?;
            }
        }
    }
    r.trial = None;
    r.answer["processes"] = json!(r.rows.len());
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn repair_prime_stays_in_session_and_out_of_timed_steps() {
        let schedule = steps("repair-developer", &["reverse"; 3], "blood", true);
        assert_eq!(schedule.len(), 5);
        assert_eq!((schedule[0].index, schedule[0].op), (0, "check"));
        assert_eq!((schedule[1].index, schedule[1].op), (0, "test"));
        assert!(schedule.iter().all(|s| s.cache == "session"));
        assert_eq!(schedule[2].index, 1);
    }
    #[test]
    fn repair_rejects_unrelated_failure() {
        let step = Step {
            index: 1,
            edit: "reverse",
            op: "test",
            cache: "session",
        };
        let mut v = json!({"executed":2,"passed":1,"failed":1,"cached":0,"ok":false,"choices":[
            {"name":"probe.m0.fixed priority","cached":false,"observation":{"stop":"Failed","detail":"assert failed in probe.m0.fixed priority"}},
            {"name":"probe.m0.case0_0","cached":false,"observation":{"stop":"Complete"}}
        ]});
        let valid = |v: &V| {
            verdict(
                &mut json!({"exit":1,"stdout":v.to_string()}),
                "blood",
                step,
                &json!({"tests":2}),
                false,
            )
            .unwrap()
        };
        assert!(valid(&v));
        v["choices"][0]["observation"]["detail"] = json!("crash");
        assert!(!valid(&v));
        v["choices"][0]["observation"]["stop"] = json!("Complete");
        v["choices"][1]["observation"] =
            json!({"stop":"Failed","detail":"assert failed in probe.m0.case0_0"});
        assert!(!valid(&v));
    }

    #[test]
    fn exact_diagnostics() {
        let s = Step {
            index: 1,
            op: "diagnostic",
            edit: "E15",
            cache: "session",
        };
        for (line, pass) in [
            ("bad json", false),
            ("{}", false),
            (r#"{"ok":false,"diagnostics":["rejected parse:"]}"#, false),
            (
                r#"{"ok":false,"diagnostics":["rejected type_mismatch: expected u64"]}"#,
                true,
            ),
        ] {
            let mut r = json!({"stdout":line,"exit":1});
            assert_eq!(
                verdict(&mut r, "blood", s, &json!({"tests":4}), false).unwrap(),
                pass
            )
        }
    }
    #[test]
    fn storage_counts_links_once() {
        let t = tempfile::tempdir().unwrap();
        let a = t.path().join("a");
        fs::write(&a, "x").unwrap();
        let size = storage(t.path()).unwrap().allocated_bytes;
        fs::hard_link(a, t.path().join("b")).unwrap();
        std::os::unix::fs::symlink("/", t.path().join("link")).unwrap();
        let s = storage(t.path()).unwrap();
        assert_eq!((s.files, s.apparent_bytes, s.allocated_bytes), (2, 2, size));
    }
}
