use super::*;
#[path = "analysis.rs"]
mod analysis;
pub fn saved(a: &Args) -> Result<V> {
    let id = a.pressure.run_id.as_deref().unwrap_or("latest");
    ensure!(
        id == "latest" || (!id.is_empty() && id.chars().all(|x| x.is_ascii_digit() || x == '-')),
        "invalid run id"
    );
    for path in paths(&a.output)?.into_iter().rev() {
        if (id == "latest" || path.ends_with(id))
            && path.join("plan.json").is_file()
            && path.join("checksums.json").is_file()
        {
            let d = lab::load(&path)?;
            ensure!(d["metadata"]["definition"]["id"] == "BW-002", "wrong study");
            return Ok(d);
        }
    }
    bail!("no complete BW-002 bundle")
}
fn text(v: &V) -> &str {
    v.as_str().unwrap_or("unavailable")
}
fn eligible(r: &V) -> bool {
    r["validated"] == true && r["warmup"] == false && r["status"] == "passed"
}
pub fn markdown(d: &V) -> String {
    let m = &d["metadata"];
    let c = &m["config"];
    let o = &c["pressure"];
    let env = &d["environment"];
    let mut s = format!(
        "# Blood Pressure · BW-002\n\nAn investigation into compiler performance under sustained development workloads.\n\n## Abstract\n\nRun {} used the {} profile on {} ({}). {} process records and {} unsuccessful observations including preparation. Scope {}. Shared CI {}.\n\n",
        text(&m["id"]),
        text(&o["profile"]),
        text(&env["cpu"]),
        text(&env["arch"]),
        d["observations"].as_array().unwrap().len(),
        d["failures"],
        c["language"].as_str().unwrap_or("Blood and Rust requested"),
        env["ci"]
    );
    s += &format!(
        "## Design\n\n{} and {}. One package per generated project. Sequential paired trials with seeded order. Each uses fresh project stores before repeated commands. Time includes launch, loading and output. Validation builds use separate stores. See studies/BW-002/HYPOTHESES.md, METHODOLOGY.md and claims.json for questions, rules and upstream scope.\n\n",
        text(&env["tools"]["blood"]),
        text(&env["tools"]["rustc"])
    );
    if o["query_profile"] == true {
        s += "Instrumented Blood run with BLOOD_QUERY_PROFILE=1. Inspect stderr in measurements.jsonl. Keep these durations separate from ordinary measurements.\n\n";
    }
    let rows = d["observations"].as_array().unwrap();
    let analysis = analysis::findings(d);
    let waits = analysis["session"].as_array().unwrap();
    let mut latest = BTreeMap::new();
    for w in waits {
        latest.insert((text(&w["pair"]), text(&w["language"])), w);
    }
    for (lang, result) in analysis["comments"].as_object().unwrap() {
        let stats = &result["delta_ns"];
        s += &format!(
            "## Matched comments · {lang}\n\nE04 replaced one space in E21 with a slash before OFFSET. Across {} complete blocks the median paired difference (E04 minus E21) was {:+.3} ms. E04 took longer in {} blocks. See findings.json for individual differences and reported recheck counts.\n\n",
            stats["n"],
            stats["median"].as_f64().unwrap() / 1e6,
            result["triple_slower"]
        );
    }
    if let Some(groups) = analysis["revisions"].as_object() {
        s += "## Revising existing comments\n\nOnly the final letter in Adjustment A changes. Marker differences subtract ordinary from triple-slash checks. Visibility differences subtract private from public. Interaction subtracts the private marker difference from the public one. Values are medians of complete within-block differences.\n\n";
        if groups.is_empty() {
            s += "No complete blocks.\n\n";
        }
        for (language, group) in groups {
            s += &format!("### {language}\n\n| Contrast | Blocks | Median ms |\n|---|---:|---:|\n");
            for (name, stats) in group["stats_ns"].as_object().unwrap() {
                s += &format!(
                    "| {} | {} | {:+.3} |\n",
                    name.replace('_', " "),
                    stats["n"],
                    stats["median"].as_f64().unwrap() / 1e6
                );
            }
            s += "\n";
        }
    }
    s += "## Observations\n\n";
    for r in rows
        .iter()
        .filter(|r| eligible(r) && r["kind"] == "triage" && r["cache"] == "oracle")
    {
        let v = &r["tests"];
        s += &format!(
            "- {} {} full rerun recorded {} passing and {} failing. Incremental counts agree {}.\n",
            text(&r["language"]),
            text(&r["edit"]),
            v["passed"],
            v["failed"],
            r["matches_incremental"]
        );
    }
    s += "\n";
    let mut kinds = strings(&m["definition"]["experiments"]);
    if o["edit"].is_string() {
        kinds.insert(0, "isolated")
    }
    for kind in kinds {
        let mut seen = std::collections::BTreeSet::new();
        s += &format!("## {kind}\n\n");
        if kind == "repair-loop" {
            if o["prime_check"] == true && o["experiment"] == "repair-loop" {
                s += "A successful check seals the initial revision before the priming test. Both setup commands are excluded from the prefixes.\n\n";
            }
            if let Some(n) = o["retries"].as_u64() {
                s += &format!(
                    "One failing invocation followed by {n} unchanged retries. Setup at step zero is excluded from cumulative comparisons.\n\n"
                );
            } else {
                s += "The developer retries the same failing revision. Defensive runs check once before the same tests. The scripted agent tries an incorrect then a correct repair. Control applies the correct edit immediately. The initial successful test primes each cache. Prefixes exclude priming and include the extra check. Positive paired savings favor checking first.\n\n";
                if let Some(stats) = analysis["repair_loop"]["statistics"]
                    .as_array()
                    .filter(|a| !a.is_empty())
                {
                    s += "| Tests | Blocks | Direct median ms | Check first median ms | Median paired saving ms |\n|---:|---:|---:|---:|---:|\n";
                    for row in stats {
                        let ms = |key: &str| row[key]["median"].as_f64().unwrap() / 1e6;
                        s += &format!(
                            "| {} | {} | {:.2} | {:.2} | {:+.2} |\n",
                            row["attempts"],
                            row["saving_ns"]["n"],
                            ms("direct_ns"),
                            ms("checked_ns"),
                            ms("saving_ns")
                        );
                    }
                    s += "\n";
                } else {
                    s += "No complete matched blocks.\n\n";
                }
            }
        }
        if kind == "cost" {
            for ((pair, l), w) in &latest {
                s += &format!(
                    "Trial {pair}, {l}, {} edits. Measured feedback {:.3} ms.\n\n",
                    w["edits"],
                    w["measured_ns"].as_f64().unwrap() / 1e6
                );
            }
            if latest.is_empty() {
                s += "No measured sessions.\n\n";
            }
            s += "See the stress-test timeline for cumulative wait. Inference time is unknown.\n\n";
            continue;
        }
        let mut table = String::new();
        for r in rows.iter().filter(|r| {
            eligible(r)
                && (r["kind"] == kind
                    || (kind == "repair-loop" && text(&r["kind"]).starts_with("repair-")))
                && r["cache"] != "validation"
        }) {
            let name = text(&r["name"]);
            if !seen.insert(name) {
                continue;
            }
            let v = &d["summary"][format!("{name} elapsed_ns")];
            table += &format!(
                "| {} | {} | {:.3} | {:.3} |\n",
                name,
                v["n"],
                v["median"].as_f64().unwrap() / 1e6,
                v["mad"].as_f64().unwrap() / 1e6
            )
        }
        if table.is_empty() {
            s += "No eligible samples.\n\n"
        } else {
            s += "| Command cell | n | Median ms | MAD ms |\n|---|---:|---:|---:|\n";
            s += &table;
            s += "\n"
        }
    }
    s += "## Failures and limitations\n\n";
    for r in rows.iter().filter(|r| r["status"] != "passed") {
        s += &format!("- {} {}\n", text(&r["name"]), text(&r["status"]))
    }
    s += &format!(
        "\nCold means empty project artifacts. Filesystem pages, compiler installation and provisioned dependencies remain warmable. The test engines and optimization policies differ. Timings alone cannot identify invalidation. No statistical significance or productivity claim. Inspect measurements.jsonl for individual observations, summary.json for dispersion, plan.json for order and metadata.json for hashes.\n\n## Reproduce\n\n```sh\nbloodwork study reproduce BW-002 --run-id {}\n```\n",
        text(&m["id"])
    );
    s
}
pub fn artifacts(d: &V, root: &Path) -> Result<()> {
    write(root.join("findings.json"), &analysis::findings(d))?;
    analysis::figures(d, &root.join("charts"))
}
fn export(a: &Args, d: &V) -> Result<PathBuf> {
    let id = text(&d["metadata"]["id"]);
    let bundle = a.output.join(id);
    let path = Path::new("dist/BW-002").join(id);
    fs::create_dir_all(path.parent().unwrap())?;
    let stage = tempfile::tempdir_in(path.parent().unwrap())?;
    let out = stage.path();
    let rows = d["observations"].as_array().unwrap();
    let mut public = vec![];
    let mut models = BTreeMap::new();
    for r in rows {
        let mut record = r.clone();
        for k in ["stdout", "stderr", "data", "argv"] {
            record.as_object_mut().unwrap().remove(k);
        }
        public.push(record);
        if let Some(key) = r["workload"].as_str() {
            ensure!(
                key.len() == 64 && key.bytes().all(|c| c.is_ascii_hexdigit()),
                "invalid model hash"
            );
            if !models.contains_key(key) {
                let p = bundle.join(key);
                models.insert(key, read(p.join("model.json"))?);
                if p.join("graph.dot").exists() {
                    fs::create_dir_all(out.join("graphs"))?;
                    fs::copy(p.join("graph.dot"), out.join(format!("graphs/{key}.dot")))?;
                }
            }
        }
    }
    let mut env = d["environment"].clone();
    env.as_object_mut().unwrap().remove("flags");
    write(
        out.join("study.json"),
        &json!({"definition":d["metadata"]["definition"],"run":id,"environment":env,"config":d["metadata"]["config"],"inputs":d["metadata"]["inputs"],"source_checksums":read(bundle.join("checksums.json"))?}),
    )?;
    write(out.join("measurements.json"), &json!(public))?;
    write(out.join("summary.json"), &d["summary"])?;
    write(out.join("workloads.json"), &json!(models))?;
    fs::write(out.join("report.md"), markdown(d))?;
    let mut documents = vec!["claims.json", "METHODOLOGY.md", "HYPOTHESES.md"];
    if rows.iter().any(|r| r["kind"] == "revisions") {
        documents.push("REVISIONS.md");
    }
    for name in documents {
        let expected = &d["metadata"]["inputs"][format!("{ROOT}/{name}")];
        let candidates = [
            bundle.join(name),
            Path::new(ROOT).join(name),
            Path::new(ROOT).join("pilot").join(name),
        ];
        if expected.is_null() {
            continue;
        }
        let source = candidates
            .into_iter()
            .find(|p| fs::read(p).is_ok_and(|b| hash(b) == *expected))
            .with_context(|| format!("restore {name} matching the input hash before export"))?;
        fs::copy(source, out.join(name.to_lowercase()))?;
    }
    artifacts(d, out)?;
    if path.exists() {
        ensure!(
            !path.is_symlink() && read(path.join("study.json"))?["run"] == id,
            "unowned export path"
        );
        ensure!(
            lab::manifest(&path)? == lab::manifest(out)?,
            "existing export differs, move it before regenerating"
        );
    } else {
        fs::rename(out, &path)?
    }
    Ok(path)
}
pub fn display_study(a: &Args, d: &V) -> Result<bool> {
    match a.word(1) {
        "export" => println!("{}", json!({"export":export(a,d)?})),
        "compare" => {
            let f = analysis::findings(d);
            ensure!(
                f["paired_observations"]
                    .as_array()
                    .is_some_and(|v| !v.is_empty())
                    || f["repair_loop"]["blocks"]
                        .as_array()
                        .is_some_and(|v| !v.is_empty()),
                "no valid pairs"
            );
            println!("{f}")
        }
        _ if a.json || a.format == "json" => println!("{}", analysis::findings(d)),
        _ => println!("{}", markdown(d)),
    }
    Ok(true)
}
