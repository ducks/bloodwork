use super::*;
use std::collections::BTreeSet;
pub fn usable(d: &V) -> Vec<&V> {
    let rows = d["observations"].as_array().unwrap();
    let bad = rows
        .iter()
        .filter(|r| !eligible(r))
        .map(|r| text(&r["pair"]))
        .collect::<BTreeSet<_>>();
    rows.iter()
        .filter(|r| eligible(r) && !bad.contains(text(&r["pair"])) && r["cache"] != "validation")
        .collect()
}
fn ratio(a: f64, b: f64) -> Option<f64> {
    (b > 0.).then(|| a / b)
}
pub fn findings(d: &V) -> V {
    let rows = usable(d);
    let mut comparisons = vec![];
    let mut waits = BTreeMap::new();
    let mut lookup = BTreeMap::new();
    let mut failures = BTreeMap::new();
    for r in d["observations"].as_array().unwrap() {
        *failures.entry(text(&r["status"])).or_insert(0) += 1
    }
    for &r in &rows {
        let (pair, l, op) = (
            text(&r["pair"]),
            text(&r["language"]),
            text(&r["operation"]),
        );
        let ns = r["elapsed_ns"].as_f64().unwrap();
        if op == "cold" || op == "noop" {
            lookup.insert((pair, l, op), ns);
        }
        if matches!(op, "check" | "diagnostic")
            && let (Some(&cold), Some(&noop)) = (
                lookup.get(&(pair, l, "cold")),
                lookup.get(&(pair, l, "noop")),
            )
        {
            comparisons.push(json!({"pair":pair,"language":l,"name":r["name"],"duration_ns":ns,"cold_ns":cold,"noop_ns":noop,"cold_over_edit":ratio(cold,ns),"edit_over_noop":ratio(ns,noop),"overhead_ns":ns-noop,"potential_fraction":r["potentially_affected_modules"].as_f64().and_then(|x|ratio(x,r["metrics"]["modules"].as_f64()?))}));
        }
        if r["kind"] == "stress-test" && r["step"] != 0 {
            let step = r["step"].as_u64().unwrap();
            let total = r["cumulative_feedback_ns"].as_u64().unwrap();
            waits.insert(format!("{pair}/{l}/{step:05}"),json!({"pair":pair,"language":l,"edits":step,"measured_ns":total,"cycles_per_feedback_second":ratio(step as f64*1e9,total as f64),"inference_ns":null}));
        }
    }
    let settings = &d["metadata"]["config"];
    let mut modeled = vec![];
    if let Some(ms) = settings["pressure"]["inference_ms"].as_u64() {
        for v in waits.values() {
            let assumed = v["edits"].as_f64().unwrap() * ms as f64 * 1e6;
            let measured = v["measured_ns"].as_f64().unwrap();
            modeled.push(json!({"pair":v["pair"],"language":v["language"],"edits":v["edits"],"assumed_sequential_inference_ms_per_edit":ms,"feedback_fraction":ratio(measured,assumed+measured)}));
        }
    }
    let mut reuse = vec![];
    for &r in &rows {
        if r["matches_incremental"] == true
            && let Some(inc) = rows.iter().find(|m| {
                m["pair"] == r["pair"]
                    && m["language"] == r["language"]
                    && m["step"] == r["step"]
                    && m["cache"] == "tests"
                    && m["operation"] == "test"
            })
        {
            let tests = &inc["tests"];
            reuse.push(json!({"name":inc["name"],"pair":inc["pair"],"reuse_ratio":ratio(tests["cached"].as_f64().unwrap(),tests["eligible"].as_f64().unwrap())}));
        }
    }
    let langs = rows
        .iter()
        .map(|r| text(&r["language"]))
        .collect::<BTreeSet<_>>();
    let mut pairs = vec![];
    let mut by_cell: BTreeMap<_, [Option<f64>; 2]> = BTreeMap::new();
    for &r in &rows {
        let name = text(&r["name"]).replace(&format!("/{}/", text(&r["language"])), "/");
        by_cell.entry((text(&r["pair"]), name)).or_default()
            [usize::from(r["language"] == "rust")] = r["elapsed_ns"].as_f64();
    }
    for ((pair, cell), values) in by_cell {
        if let [Some(b), Some(r)] = values {
            pairs.push(json!({"pair":pair,"cell":cell,"blood_ns":b,"rust_ns":r,"rust_over_blood":ratio(r,b),"blood_minus_rust_ns":b-r}));
        }
    }
    let mut groups: BTreeMap<&str, Vec<f64>> = BTreeMap::new();
    for pair in &pairs {
        if let Some(v) = pair["rust_over_blood"].as_f64() {
            groups.entry(text(&pair["cell"])).or_default().push(v)
        }
    }
    let seed = settings["seed"].as_u64().unwrap_or_default();
    let ratios = groups
        .into_iter()
        .map(|(cell, v)| {
            let interval = bootstrap(&v, seed);
            (
                cell,
                json!({"paired_ratios":bench::stats(v),"exploratory_median_95":interval}),
            )
        })
        .collect::<BTreeMap<_, _>>();
    let mut findings = json!({"schema":1,"comments":comment_pairs(&rows),"ratios":ratios,"bootstrap_seed":seed,"modeled":modeled,"verified_reuse":reuse,"id":d["metadata"]["id"],"profile":d["metadata"]["config"]["pressure"]["profile"],"languages":langs,"states":failures,"incremental":comparisons,"paired_observations":pairs,"session":waits.values().collect::<Vec<_>>(),"limitations":"Descriptive only. No inference or energy measurements. No ranking across unlike commands."});
    if rows.iter().any(|r| r["kind"] == "revisions") {
        findings["revisions"] = revision_contrasts(&rows);
    }
    if settings["pressure"]["experiment"] == "repair-loop" {
        findings["repair_loop"] = repair_pairs(&rows);
    }
    findings
}

// The four starting revisions differ by design. Match the blocks by
// workload, target and iteration, never by identical source digest.
fn revision_contrasts(rows: &[&V]) -> V {
    let mut blocks = BTreeMap::new();
    for &r in rows {
        if r["kind"] != "revisions" || r["operation"] != "check" {
            continue;
        }
        let Some(i) = REVISIONS.iter().position(|&id| r["edit"] == id) else {
            continue;
        };
        let key = (
            text(&r["language"]),
            r["iteration"].as_u64(),
            text(&r["workload"]),
            r["target"].as_u64(),
        );
        blocks.entry(key).or_insert([None; 4])[i] = r["elapsed_ns"].as_f64();
    }
    let mut groups: BTreeMap<_, Vec<V>> = BTreeMap::new();
    for ((lang, iter, _, target), arms) in blocks {
        let (Some(iter), Some(_), [Some(a), Some(b), Some(c), Some(d)]) = (iter, target, arms)
        else {
            continue;
        };
        groups.entry(lang).or_default().push(json!({
            "iteration":iter,
            "private_marker": b-a,
            "public_marker": d-c,
            "ordinary_visibility": c-a,
            "triple_visibility": d-b,
            "interaction": (d-c)-(b-a)
        }));
    }
    let mut result = json!({});
    for (lang, pairs) in groups {
        let mut stats = json!({});
        for name in [
            "private_marker",
            "public_marker",
            "ordinary_visibility",
            "triple_visibility",
            "interaction",
        ] {
            stats[name] = bench::stats(pairs.iter().map(|v| v[name].as_f64().unwrap()).collect());
        }
        result[lang] = json!({"blocks_ns":pairs,"stats_ns":stats});
    }
    result
}

#[test]
fn revision_contrasts_require_complete_blocks() {
    let mut rows = vec![];
    for iteration in 0..3 {
        for (edit, ns) in REVISIONS.into_iter().zip([10, 23, 8, 30]) {
            rows.push(
                json!({"iteration":iteration,"pair":format!("{iteration}-{edit}"),
                "operation":"check","kind":"revisions","language":"blood","edit":edit,
                "validated":true,"status":"passed","target":0,"workload":"model",
                "warmup":iteration==0,"elapsed_ns":ns}),
            );
        }
    }
    rows.pop();
    let d = json!({"observations":rows});
    let summary = revision_contrasts(&usable(&d));
    let stats = &summary["blood"]["stats_ns"];
    assert_eq!(stats["private_marker"]["n"], 1);
    assert_eq!(stats["ordinary_visibility"]["median"], -2.0);
    assert_eq!(stats["interaction"]["median"], 9.0);
}

// Pair only within an iteration and an identical pre-edit revision.
// usable() already excludes warmups and failed validation groups.
fn comment_pairs(rows: &[&V]) -> V {
    let mut blocks = BTreeMap::new();
    for &r in rows {
        if r["kind"] != "comments" || r["operation"] != "check" {
            continue;
        }
        let key = (
            text(&r["language"]),
            r["iteration"].as_u64(),
            text(&r["before"]),
        );
        let arm = match text(&r["edit"]) {
            "E21" => 0,
            "E04" => 1,
            _ => continue,
        };
        blocks.entry(key).or_insert([None; 2])[arm] = Some(r);
    }
    let mut groups: BTreeMap<_, Vec<V>> = BTreeMap::new();
    for ((language, iteration, _), arms) in blocks {
        let (Some(iteration), [Some(plain), Some(doc)]) = (iteration, arms) else {
            continue;
        };
        let delta = doc["elapsed_ns"].as_f64().unwrap() - plain["elapsed_ns"].as_f64().unwrap();
        groups.entry(language).or_default().push(json!({
            "iteration":iteration, "delta_ns":delta,
            "plain_rechecked":plain["rechecked_definitions"],
            "triple_rechecked":doc["rechecked_definitions"]
        }));
    }
    let mut result = json!({});
    for (language, pairs) in groups {
        let deltas: Vec<_> = pairs
            .iter()
            .map(|x| x["delta_ns"].as_f64().unwrap())
            .collect();
        let slower = deltas.iter().filter(|&&d| d > 0.).count();
        result[language] =
            json!({"pairs":pairs,"triple_slower":slower,"delta_ns":bench::stats(deltas)});
    }
    result
}

#[test]
fn matched_comments_only() {
    let mut rows = vec![];
    for (iteration, edit, ns) in [
        (1, "E04", 10),
        (1, "E21", 18),
        (2, "E04", 200),
        (3, "E21", 5),
        (3, "E04", 99),
        (4, "E21", 2),
        (4, "E04", 8),
    ] {
        rows.push(
            json!({"kind":"comments","language":"blood","iteration":iteration,
            "pair":format!("{iteration}-{edit}"),"operation":"check","edit":edit,"elapsed_ns":ns,
            "before":if iteration==3 && edit=="E04" {"other"} else {"base"},
            "validated":true,"warmup":false,"status":"passed"}),
        );
    }
    rows.push(json!({"pair":"4-E04","status":"failed"}));
    let d = json!({"observations":rows});
    let summary = comment_pairs(&usable(&d));
    assert_eq!(summary["blood"]["delta_ns"]["median"], -8.0);
    assert_eq!(summary["blood"]["delta_ns"]["n"], 1);
    assert_eq!(summary["blood"]["triple_slower"], 0);
    assert!(summary["blood"]["pairs"][0]["plain_rechecked"].is_null());
}

fn points(d: &V, number: usize) -> BTreeMap<String, V> {
    let mut groups: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    let mut seen = BTreeSet::new();
    for r in usable(d).into_iter().rev() {
        let (k, op, c, l, e) = (
            text(&r["kind"]),
            text(&r["operation"]),
            text(&r["cache"]),
            text(&r["language"]),
            text(&r["edit"]),
        );
        let i = r["step"].as_u64().unwrap();
        let n = &r["metrics"]["modules"];
        let t = text(&r["topology"]);
        let ms = r["elapsed_ns"].as_f64().unwrap() / 1e6;
        let mut add =
            |label: String, v: f64| groups.entry(format!("{label} / {l}")).or_default().push(v);
        match number {
            1 if k == "baseline" && matches!(op, "cold" | "warm" | "noop")
                || k == "paper-cut" && e == "E06" && op == "check" =>
            {
                add(format!("{op} {e}"), ms)
            }
            2 if k == "paper-cut" && op == "check" => add(format!("{n} modules {e}"), ms),
            3 if (k == "surgery" && e == "E09" || k == "paper-cut" && e == "E06")
                && op == "check" =>
            {
                add(e.into(), ms)
            }
            4 if k == "hypertension" && matches!(op, "cold" | "noop" | "check") => {
                add(format!("{:05} {op} {e}", n.as_u64().unwrap()), ms)
            }
            5 if k == "topology" && op == "check" => add(format!("{t} {e}"), ms),
            6 | 7 | 12 if k == "stress-test" && i > 0 => {
                if number == 12 && seen.insert((text(&r["pair"]), l, i)) {
                    add(
                        format!("{i:05}"),
                        r["cumulative_feedback_ns"].as_f64().unwrap() / 1e6,
                    )
                }
                if c == "session" && number != 12 {
                    add(
                        format!("{i:05} {e}"),
                        if number == 7 {
                            r["storage"]["allocated_bytes"].as_f64().unwrap() / 1048576.
                        } else {
                            ms
                        },
                    )
                }
            }
            8 if k == "triage" && op == "test" && c == "tests" && i == 1 => {
                for key in ["eligible", "executed", "cached", "failed"] {
                    add(format!("{e} {key}"), r["tests"][key].as_f64().unwrap())
                }
            }
            9 if k == "diagnostics" && op == "diagnostic" => {
                if let Some(ns) = r["diagnostic"]["first_relevant_ns"].as_f64() {
                    add(e.into(), ns / 1e6)
                }
            }
            10 if k == "recovery" && c == "session" => add(format!("{i} {op} {e}"), ms),
            11 if (k == "soft-serve" || k == "triage")
                && e == "E13"
                && op == "test"
                && c == "tests"
                || k == "soft-serve" && i == 1 && op == "test" =>
            {
                add(format!("{k} regression"), ms)
            }
            _ => {}
        }
    }
    groups
        .into_iter()
        .map(|(k, v)| (k, bench::stats(v)))
        .collect()
}
pub fn figures(d: &V, dest: &Path) -> Result<()> {
    fs::create_dir_all(dest)?;
    if d["failures"] != 0 || d["metadata"]["config"]["language"].is_string() {
        return Ok(());
    }
    for (idx, title) in [
        "Resting Pressure",
        "The Paper Cut",
        "Open Heart Surgery",
        "Hypertension",
        "Circulatory Problems",
        "The Stress Test",
        "Blood Loss",
        "Triage",
        "Emergency Room",
        "Recovery Time",
        "Second Opinion",
        "The Cost of Waiting",
    ]
    .iter()
    .enumerate()
    {
        let num = idx + 1;
        let data = points(d, num);
        if data.is_empty()
            || data.keys().any(|key| {
                let label = key.rsplit_once(" / ").unwrap().0;
                ["rust", "blood"]
                    .iter()
                    .any(|l| !data.contains_key(&format!("{label} / {l}")))
            })
            || num == 11 && data.len() < 4
            || num == 3 && data.len() < 4
        {
            continue;
        }
        let unit = match num {
            7 => "allocated MiB",
            8 => "tests",
            12 => "cumulative ms",
            _ => "ms",
        };
        let stem = format!("figure-{num:02}");
        write(
            dest.join(format!("{stem}.json")),
            &json!({"unit":unit,"title":title,"series":data}),
        )?;
        let max = data
            .values()
            .filter_map(|v| v["median"].as_f64())
            .fold(0.001, f64::max);
        let stride = data.len().div_ceil(120);
        let entries = data
            .iter()
            .enumerate()
            .filter(|(i, _)| (i / 2) % stride == 0)
            .collect::<Vec<_>>();
        let height = 110 + entries.len() * 26;
        let mut svg = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="960" height="{height}" viewBox="0 0 960 {height}" role="img"><title>{title} in {unit}</title><rect width="100%" height="100%" fill="#FEFAF0"/><g font-family="monospace" fill="#090806" font-size="14"><text x="18" y="30" font-size="20" font-weight="bold">FIG {num:02} / {title}</text><text x="18" y="55" fill="#6B625D">Median {unit} · linear from zero · every {stride} pair(s) · descriptive only</text><path stroke="#6B625D" d="M324 69 V{height}"/>"##
        );
        for (row, (_, (key, stats))) in entries.iter().enumerate() {
            let y = 90 + row * 26;
            let v = stats["median"].as_f64().unwrap();
            let w = 406. * v / max;
            let color = if key.ends_with("blood") {
                "#B9000C"
            } else {
                "#090806"
            };
            svg += &format!(
                r#"<text x="18" y="{y}">{key}</text><rect x="325" y="{}" width="{w:.2}" height="12" fill="{color}"/><text x="750" y="{y}">{v:.3}  n={}</text>"#,
                y - 11,
                stats["n"]
            );
        }
        fs::write(dest.join(format!("{stem}.svg")), svg + "</g></svg>")?;
    }
    Ok(())
}
#[test]
fn ratios() {
    assert_eq!(ratio(1., 0.), None);
    assert_eq!(ratio(6., 2.), Some(3.));
}

fn bootstrap(v: &[f64], mut seed: u64) -> Option<[f64; 2]> {
    if v.len() < 20 {
        return None;
    }
    let mut medians = Vec::with_capacity(1000);
    let mut sample = vec![0.; v.len()];
    for _ in 0..1000 {
        for x in &mut sample {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            *x = v[(seed >> 32) as usize % v.len()];
        }
        sample.sort_by(f64::total_cmp);
        medians.push((sample[(v.len() - 1) / 2] + sample[v.len() / 2]) / 2.);
    }
    medians.sort_by(f64::total_cmp);
    Some([medians[24], medians[974]])
}
#[test]
fn stable_interval() {
    assert_eq!(bootstrap(&[1.], 42), None);
    let data = (0..30).map(f64::from).collect::<Vec<_>>();
    assert_eq!(bootstrap(&data, 42), bootstrap(&data, 42));
    assert_eq!(bootstrap(&[5.; 20], 42), Some([5., 5.]));
}

// Compare the cost of reaching the same numbered test verdict. The extra
// check is part of the defensive prefix, including the very first verdict.
fn repair_pairs(rows: &[&V]) -> V {
    let mut blocks = BTreeMap::new();
    for &r in rows {
        if r["step"] == 0 && r["operation"] == "check" {
            continue;
        }
        let arm = match text(&r["kind"]) {
            "repair-developer" => 0,
            "repair-defensive" => 1,
            _ => continue,
        };
        let key = (r["iteration"].as_u64(), text(&r["workload"]));
        blocks
            .entry(key)
            .or_insert_with(|| [Vec::new(), Vec::new()])[arm]
            .push(r);
    }
    let mut pairs = vec![];
    for ((iteration, workload), [direct, checked]) in blocks {
        if direct.len() != 4
            || checked.len() != 5
            || direct[0]["revision"] != checked[0]["revision"]
            || !direct[1]["revision"].is_string()
            || checked[1]["operation"] != "check"
            || direct[1..]
                .iter()
                .chain(&checked[1..])
                .any(|r| r["revision"] != direct[1]["revision"])
            || direct[1..].iter().zip(&checked[2..]).any(|(a, b)| {
                a["operation"] != "test"
                    || b["operation"] != "test"
                    || a["tests"]["outcomes"] != b["tests"]["outcomes"]
            })
        {
            continue;
        }
        let mut direct_ns = 0;
        let mut checked_ns = checked[1]["elapsed_ns"].as_i64().unwrap();
        let mut prefixes = vec![];
        for (a, b) in direct[1..].iter().zip(&checked[2..]) {
            direct_ns += a["elapsed_ns"].as_i64().unwrap();
            checked_ns += b["elapsed_ns"].as_i64().unwrap();
            prefixes.push(json!({"direct_ns":direct_ns,"checked_ns":checked_ns,"saving_ns":direct_ns-checked_ns}));
        }
        pairs.push(json!({"iteration":iteration,"workload":workload,"prefixes":prefixes}));
    }
    let mut stats = vec![];
    if !pairs.is_empty() {
        for index in 0..3usize {
            let mut measures = json!({"attempts":index+1});
            for metric in ["direct_ns", "checked_ns", "saving_ns"] {
                measures[metric] = bench::stats(
                    pairs
                        .iter()
                        .map(|p| p["prefixes"][index][metric].as_f64().unwrap())
                        .collect(),
                );
            }
            stats.push(measures);
        }
    }
    json!({"blocks":pairs,"statistics":stats})
}

#[test]
fn repair_pair_requires_matching_sources_and_includes_check() {
    let mut rows = vec![];
    for (kind, n) in [("repair-developer", 4), ("repair-defensive", 5)] {
        for i in 0..n {
            let check = n == 5 && i == 1;
            rows.push(json!({"kind":kind,"iteration":0,"workload":"m","revision":if i==0{"base"}else{"broken"},
                "operation":if check{"check"}else{"test"},"elapsed_ns":if i==0{1000}else if check{15}else if n==4{10}else{2}}));
        }
    }
    let analyze = |v: &[V]| repair_pairs(&v.iter().collect::<Vec<_>>());
    let result = analyze(&rows);
    assert_eq!(result["blocks"][0]["prefixes"][0]["saving_ns"], -7);
    assert_eq!(result["blocks"][0]["prefixes"][2]["saving_ns"], 9);
    assert_eq!(analyze(&rows[..8])["blocks"], json!([]));
    rows[8]["revision"] = json!("other");
    assert_eq!(analyze(&rows)["blocks"], json!([]));
}
