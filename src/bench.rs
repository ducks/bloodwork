use super::*;
use ice::{History, Scenario};
fn median(v: &[f64]) -> f64 {
    (v[(v.len() - 1) / 2] + v[v.len() / 2]) / 2.0
}
pub fn stats(mut v: Vec<f64>) -> V {
    if v.is_empty() {
        return V::Null;
    }
    v.sort_by(f64::total_cmp);
    let n = v.len();
    let mean = v.iter().sum::<f64>() / n as f64;
    let m = median(&v);
    let mut deviations = v.iter().map(|x| (x - m).abs()).collect::<Vec<_>>();
    deviations.sort_by(f64::total_cmp);
    let sd = if n > 1 {
        json!((v.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n - 1) as f64).sqrt())
    } else {
        V::Null
    };
    json!({"n":n,"min":v[0],"max":v[n-1],"mean":mean,"median":m,"mad":median(&deviations),"sample_sd":sd,"p95":v[(95*n).div_ceil(100)-1]})
}
pub fn summary(rows: &[V]) -> V {
    let mut groups: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    for r in rows {
        if matches!(
            r["name"].as_str(),
            Some("blood-build" | "go-build" | "zig-build")
        ) || r["status"] != "passed"
            || r["validated"] != true
            || r["warmup"] == true
        {
            continue;
        }
        let units = if r["study"] == "BW-002" {
            &[
                "elapsed_ns",
                "peak_rss_bytes",
                "user_ns",
                "system_ns",
                "cache_growth_bytes",
            ][..]
        } else {
            &["elapsed_ns", "bytes", "peak_rss_bytes"][..]
        };
        for &unit in units {
            if let Some(n) = r[unit].as_f64() {
                groups
                    .entry(format!("{} {unit}", r["name"].as_str().unwrap()))
                    .or_default()
                    .push(n)
            }
        }
    }
    json!(
        groups
            .into_iter()
            .map(|(k, mut v)| {
                let mut s = stats(v.clone());
                if rows.first().is_some_and(|r| r["study"] == "BW-002") {
                    v.sort_by(f64::total_cmp);
                    s["p90"] = json!(v[(90 * v.len()).div_ceil(100) - 1]);
                    s["p99"] = json!(if v.len() >= 100 {
                        v.last().map(|_| v[(99 * v.len()).div_ceil(100) - 1])
                    } else {
                        None
                    });
                }
                (k, s)
            })
            .collect::<BTreeMap<_, _>>()
    )
}
pub fn worker(path: &str) -> Result<()> {
    let s = Scenario::parse(&fs::read(path)?)?;
    println!("{}", serde_json::to_string(&ice::schedule(&s))?);
    Ok(())
}
fn runtime(
    a: &Args,
    r: &mut Run,
    cases: &V,
    langs: &[&str],
    bins: &BTreeMap<&str, ice::Worker>,
) -> Result<()> {
    for c in cases.as_array().context("execution.cases")? {
        let name = c[0].as_str().context("name")?;
        if a.smoke && name != "queue-small" {
            continue;
        }
        let mut s = ice::generate(
            a.seed,
            c[1].as_u64().context("size")? as usize,
            c[2].as_u64().context("drones")?,
            c[3].as_bool().context("failures")?,
        );
        s.name = name.into();
        if name == "burst" || name.starts_with("queue") {
            for e in &mut s.events {
                e.at_ms = 0;
                e.value = 1
            }
        }
        let p = r.dir.join(format!("{name}.json"));
        write(&p, &json!(s))?;
        let bytes = fs::read(&p)?;
        let s = Scenario::parse(&bytes)?;
        let rust = std::env::current_exe()?;
        for &lang in langs {
            let mut args = if lang == "rust" {
                vec![rust.to_str().unwrap(), "worker"]
            } else if let Some(b) = bins.get(lang) {
                b.command()?
            } else {
                continue;
            };
            args.push(p.to_str().unwrap());
            let mut row = r.exec(
                &format!("{lang}-{name}"),
                Path::new("."),
                &args,
                &r.tmp.path().join("exec"),
            )?;
            if lang == "python" {
                row["argv"][args.len() - 1] = json!(format!("{name}.json"));
            } else {
                row["argv"] = json!([lang, format!("{name}.json")]);
            }
            row["input_sha256"] = json!(hash(&bytes));
            let result = serde_json::from_value::<History>(parsed(&row))
                .map_err(anyhow::Error::from)
                .and_then(|h| ice::validate(&s, &h));
            check(&mut row, result.is_ok());
            if let Err(e) = result {
                row["data"] = json!(e.to_string())
            }
            r.push(row)
        }
    }
    Ok(())
}
fn compilation(r: &mut Run, lang: &str, profile: &str, suite: &str) -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let p = tmp.path().join("hello");
    copy(Path::new("experiments/001-hello-world"), &p)?;
    fs::copy("benchmarks/hello.rs", p.join("main.rs"))?;
    let cache = tempfile::tempdir()?;
    let mut args = match (lang, profile) {
        ("blood", "check") => vec!["blood", "--json", "check"],
        ("blood", "test") => vec!["blood", "--json", "test"],
        ("blood", _) => vec![
            "blood",
            "build",
            if profile == "release" {
                "--release"
            } else {
                "--dev"
            },
            "-o",
            "app",
        ],
        (_, "check") => vec!["rustc", "--emit=metadata", "main.rs"],
        (_, "test") => vec!["rustc", "--test", "main.rs", "-o", "app"],
        _ => vec!["rustc", "main.rs", "-o", "app"],
    };
    if lang == "rust" && profile == "release" {
        args.push("-O")
    }
    for phase in ["cold", "warm", "noop"] {
        if phase == "noop" && profile != "check" {
            continue;
        }
        if suite != "compilation" && phase != "cold" {
            continue;
        }
        let name = format!("{suite}-{lang}-{profile}-{phase}");
        let mut row = r.exec(&name, &p, &args, cache.path())?;
        let v = parsed(&row);
        let mut exec_row = None;
        let mut ok = row["exit"] == 0;
        if lang == "blood" && ["check", "test"].contains(&profile) {
            ok &= v["ok"] == true && (profile != "test" || v["passed"] == 1);
            row["peak_rss_bytes"] = v["peak_rss_bytes"].clone();
            if suite == "memory" {
                ok &= row["peak_rss_bytes"].is_number()
            }
        } else if profile != "check" && ok {
            let mut run = r.exec(&format!("{name}-execute"), &p, &["./app"], cache.path())?;
            ok = run["exit"] == 0 && (profile == "test" || run["stdout"] == "hello\n");
            check(&mut run, ok);
            exec_row = Some(run);
            if ok {
                row["bytes"] = json!(p.join("app").metadata()?.len())
            }
        }
        check(&mut row, ok);
        r.push(row);
        if let Some(run) = exec_row {
            r.push(run)
        }
        if !ok {
            break;
        }
        if suite == "binary-size" {
            if cfg!(target_os = "linux") {
                let deps = r.exec(&format!("{name}-links"), &p, &["ldd", "app"], cache.path())?;
                r.push(deps)
            }
            let mut strip = r.exec(
                &format!("{name}-stripped"),
                &p,
                &["strip", "app"],
                cache.path(),
            )?;
            if strip["exit"] == 0 {
                strip["bytes"] = json!(p.join("app").metadata()?.len());
                check(&mut strip, true)
            }
            r.push(strip)
        }
    }
    Ok(())
}
pub fn run(a: &Args, r: &mut Run) -> Result<()> {
    let suites = read("benchmarks/suites.json")?;
    write(r.dir.join("definitions.json"), &suites)?;
    let enabled = |name: &str| {
        a.suite.as_ref().is_none_or(|s| s == name)
            && (!a.smoke || a.suite.is_some() || name == "execution")
    };
    let mut workers = ice::LANGUAGES.to_vec();
    ensure!(
        suites["execution"]["languages"] == json!(workers),
        "execution language definition mismatch"
    );
    let mut langs = vec!["rust", "blood"];
    if let Some(l) = a.language.as_deref() {
        workers.retain(|&lang| lang == l);
        langs.retain(|&lang| lang == l)
    }
    let bins = if enabled("execution") {
        ice::prepare(r, &workers)?
    } else {
        BTreeMap::new()
    };
    for i in 0..(a.warmup + a.iterations) {
        if i > 0 || a.seed % 2 == 1 {
            workers.rotate_left(1);
            langs.reverse()
        }
        for (name, def) in suites.as_object().unwrap() {
            if !enabled(name) {
                continue;
            }
            r.trial = Some((name.clone(), i, i < a.warmup));
            match name.as_str() {
                "execution" => runtime(a, r, &def["cases"], &workers, &bins)?,
                "compilation" | "binary-size" => {
                    for profile in def["profiles"].as_array().context("missing profiles")? {
                        for lang in &langs {
                            compilation(r, lang, profile.as_str().unwrap(), name)?
                        }
                    }
                }
                "memory" if langs.contains(&"blood") => compilation(r, "blood", "check", name)?,
                "verification" | "incremental" | "diagnostics" => {
                    if langs.contains(&"blood") {
                        let id = def["experiment"].as_str().context("experiment")?;
                        experiments::one(r, id, &experiments::list(id)?)?
                    }
                    if name == "verification" && langs.contains(&"rust") {
                        let t = Instant::now();
                        let proof = ice::model::explore()?;
                        r.push(json!({"name":"rust-model","elapsed_ns":t.elapsed().as_nanos(),"validated":true,"status":"passed","model":proof}))
                    }
                }
                _ => (),
            }
            r.trial = None;
        }
    }
    ensure!(
        !r.rows.is_empty(),
        "unknown or unsupported language/suite combination"
    );
    Ok(())
}

#[test]
fn repeated_measurements_roundtrip() {
    let mut rows = vec![];
    for v in [1965352, 2023262, 2029707] {
        rows.push(json!({"name":"case","elapsed_ns":v,"validated":true,"status":"passed"}))
    }
    for (status, warmup, validated) in [
        ("failed", false, true),
        ("passed", true, true),
        ("passed", false, false),
    ] {
        rows.push(json!({"name":"case","status":status,"elapsed_ns":1,"warmup":warmup,"validated":validated}))
    }
    let s = summary(&rows);
    assert_eq!(s["case elapsed_ns"]["n"], 3);
    assert_eq!(s["case elapsed_ns"]["median"], 2023262.0);
    assert_eq!(s, serde_json::from_str::<V>(&s.to_string()).unwrap());
}
#[test]
fn pressure_stats() {
    assert!(stats(vec![]).is_null());
    assert_eq!(stats(vec![2.])["sample_sd"], V::Null);
    assert_eq!(stats(vec![1., 1., 1., 1e12])["mad"], 0.);
}
