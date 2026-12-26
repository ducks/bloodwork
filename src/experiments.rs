use super::*;
pub fn list(id: &str) -> Result<V> {
    let mut items = BTreeMap::new();
    for dir in paths("experiments")? {
        let m = read(dir.join("experiment.json"))?;
        let key = m["id"].as_str().context("missing id")?.to_owned();
        ensure!(items.insert(key, m).is_none(), "duplicate id");
    }
    if id.is_empty() {
        Ok(json!(items))
    } else {
        items.remove(id).context("unknown id")
    }
}
pub fn run(a: &Args, r: &mut Run) -> Result<()> {
    ensure!(a.all || !a.word(2).is_empty(), "select ID or --all");
    let all = list("")?;
    for (id, m) in all.as_object().unwrap() {
        if !a.all && a.word(2) != id {
            continue;
        }
        let start = r.rows.len();
        r.timeout = a
            .timeout
            .min(m["timeout"].as_u64().context("manifest timeout")?);
        if let Err(e) = one(r, id, m) {
            r.note(id, "infrastructure_error", json!(clean(&e.to_string())))
        }
        r.answer[id] = r.rows[start..]
            .iter()
            .find(|v| v["status"] != "passed")
            .map_or(json!("passed"), |v| v["status"].clone());
    }
    ensure!(!r.rows.is_empty(), "unknown experiment");
    Ok(())
}
struct Case<'a> {
    id: &'a str,
    p: PathBuf,
    cache: PathBuf,
    r: &'a mut Run,
}
impl Case<'_> {
    fn step(&mut self, label: &str, args: &[&str], expected: &str) -> Result<V> {
        let name = format!("{}-{label}", self.id);
        let mut row = self.r.exec(&name, &self.p, args, &self.cache)?;
        let v = parsed(&row);
        let ok = if let Some(code) = expected.strip_prefix("reject:") {
            let diag = &v["diagnostics"][0];
            row["diagnostic"] = diag.clone();
            row["expected"] = json!(code);
            row["exit"] == 1
                && v["ok"] == false
                && diag
                    .as_str()
                    .is_some_and(|s| s.contains(&format!("rejected {code}:")))
        } else if expected == "property" {
            row["exit"] == 1
                && v["failed"] == 1
                && v["choices"][0]["observation"]["detail"]
                    .as_str()
                    .is_some_and(|s| s.starts_with("assertion_failed:"))
        } else if expected == "ok" {
            v["ok"] == true && (!args.contains(&"test") || v["passed"].as_u64().unwrap_or(0) > 0)
        } else {
            expected.is_empty() || row["stdout"] == expected
        };
        if ok && (expected.starts_with("reject:") || expected == "property") {
            row["status"] = json!("passed");
            row["expected_failure"] = json!(true)
        }
        check(&mut row, ok);
        self.r.push(row);
        Ok(v)
    }
    fn build(&mut self, release: bool, want: &str) -> Result<()> {
        let mode = if release { "--release" } else { "--dev" };
        self.step(mode, &["blood", "build", mode, "-o", "app"], "")?;
        if self.p.join("app").is_file() {
            self.r.note(
                &format!("{}-{mode}-size", self.id),
                "passed",
                json!({"bytes":self.p.join("app").metadata()?.len()}),
            );
            self.step("execute", &["./app"], want)?;
            if cfg!(target_os = "linux") {
                self.step("dependencies", &["ldd", "app"], "")?;
            }
            fs::remove_file(self.p.join("app"))?;
        } else {
            self.r.note(self.id, "failed", json!("missing artifact"))
        }
        Ok(())
    }
}
pub fn verify_dir() -> PathBuf {
    std::env::var_os("BLOOD_VERIFY")
        .map(PathBuf::from)
        .unwrap_or_else(|| ".tools/verify".into())
}
pub fn one(r: &mut Run, id: &str, m: &V) -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let p = tmp.path().join("probe");
    let store = tempfile::tempdir()?;
    let cache = store.path().to_owned();
    let src = PathBuf::from(format!("experiments/{id}-{}", m["name"].as_str().unwrap()));
    copy(&src, &p)?;
    if id == "005" {
        if !verify_dir().exists() {
            r.note(id, "blocked", json!("missing verify, run make setup"));
            return Ok(());
        }
        copy(&verify_dir(), &tmp.path().join("pkg/verify"))?;
        fs::write(
            tmp.path().join("workspace.blood"),
            r#"Workspace { members: ["probe","pkg/verify"] }"#,
        )?;
    }
    if !r.blood_ready() {
        r.note(
            id,
            "blocked",
            json!("Blood 0.0.23 required, run make setup"),
        );
        return Ok(());
    }
    let mut c = Case {
        id,
        p: p.clone(),
        cache,
        r,
    };
    if id == "008" {
        return incremental(&mut c);
    }
    if id == "001" {
        c.step("new", &["blood", "new", "../hello"], "")?;
    }
    c.step("check", &["blood", "--json", "check"], "ok")?;
    let mut test = vec!["blood", "--json", "test"];
    match id {
        "004" => test.extend(["--seed", "0"]),
        "005" => test.extend(["main.blood", "--show-output"]),
        "006" => test.extend(["--engine", "vm"]),
        _ => (),
    }
    c.step("test", &test, "ok")?;
    match id {
        "001" => {
            c.build(false, "hello\n")?;
            c.build(true, "hello\n")?
        }
        "002" => {
            fs::write(p.join("size"), "41")?;
            c.build(false, "41\n")?
        }
        "004" => {
            fs::copy(p.join("bug.fixture"), p.join("main.blood"))?;
            let v = c.step("mutant", &test, "property")?;
            if let Some(token) = v["choices"][0]["observation"]["reduced"].as_str() {
                c.step(
                    "replay",
                    &["blood", "--json", "test", "--replay", token],
                    "property",
                )?;
            } else {
                c.r.note(id, "failed", json!("no replay token"))
            }
        }
        "009" => {
            c.build(true, "42\n")?;
            c.step(
                "wasi",
                &[
                    "blood",
                    "build",
                    "--release",
                    "--target",
                    "wasm32-wasip1",
                    "-o",
                    "sum.wasm",
                ],
                "",
            )?;
            if p.join("sum.wasm").exists() {
                c.step("gzip", &["gzip", "-kn", "sum.wasm"], "")?;
                c.r.note("009-size","passed",json!({"wasm_bytes":p.join("sum.wasm").metadata()?.len(),"gzip_bytes":p.join("sum.wasm.gz").metadata()?.len()}));
                c.step("wasmtime", &["wasmtime", "sum.wasm"], "42\n")?;
            } else {
                c.r.note(id, "failed", json!("missing wasm"))
            }
        }
        "010" | "007" => {
            for (name, code) in [
                ("type", "type_mismatch"),
                ("arguments", "argument_arity_mismatch"),
                ("ownership", "use_after_move"),
                ("refinement", "contract_violation_static"),
                ("service", "service_wiring"),
                ("unknown", "unbound_name"),
                ("return", "type_mismatch"),
            ] {
                if id == "007" && name != "refinement" {
                    continue;
                }
                fs::copy(src.join(format!("{name}.fixture")), p.join("main.blood"))?;
                c.step(
                    name,
                    &["blood", "--json", "check"],
                    &format!("reject:{code}"),
                )?;
            }
        }
        _ => (),
    }
    Ok(())
}
fn incremental(c: &mut Case) -> Result<()> {
    for (label, file, from, to) in [
        ("implementation", "left", "+ 1", "+ 2"),
        ("interface", "shared", "read()", "read(delta: u64 = 0)"),
        ("leaf", "right", "+ 1", "+ 3"),
        ("shared", "shared", "{ 1 }", "{ 2 }"),
        ("test", "main", "left.read() > 0", "left.read() >= 1"),
    ] {
        let path = c.p.join(format!("{file}.blood"));
        let original = fs::read_to_string(&path)?;
        let trial = tempfile::tempdir()?;
        c.cache = trial.path().to_owned();
        for (phase, verb) in [
            ("initial", "check"),
            ("no-change", "check"),
            ("initial", "test"),
            ("no-change", "test"),
            ("edit", "check"),
            ("affected", "test"),
        ] {
            if phase == "edit" {
                ensure!(original.contains(from), "edit drift");
                fs::write(&path, original.replace(from, to))?;
            }
            let observation = c.step(
                &format!("{label}-{phase}-{verb}"),
                &["blood", "--json", verb],
                "ok",
            )?;
            if phase == "no-change"
                && verb == "check"
                && observation["ok"] == true
                && observation["rechecked"] != 0
            {
                c.r.note(
                    "008-reuse",
                    "failed",
                    json!("unchanged check rechecked definitions"),
                );
            }
        }
        fs::write(path, original)?;
    }
    Ok(())
}
