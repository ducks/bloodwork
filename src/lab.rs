use super::*;
use std::os::unix::process::ExitStatusExt;
use std::sync::atomic::{AtomicBool, Ordering};
static STOP: AtomicBool = AtomicBool::new(false);
extern "C" fn interrupt(_: libc::c_int) {
    STOP.store(true, Ordering::Relaxed)
}
pub fn handle_interrupts() {
    // Only set an atomic flag in the handler. Cleanup and persistence run in normal code.
    unsafe {
        for sig in [libc::SIGINT, libc::SIGTERM] {
            libc::signal(sig, interrupt as *const () as libc::sighandler_t);
        }
    }
}
use sha2::{Digest, Sha256};
use std::{
    io::Write,
    os::unix::process::CommandExt,
    process::{Command, Stdio},
    time::Duration,
};
pub fn read(path: impl AsRef<Path>) -> Result<V> {
    Ok(serde_json::from_slice(
        &fs::read(path.as_ref()).with_context(|| path.as_ref().display().to_string())?,
    )?)
}
pub fn write(path: impl AsRef<Path>, v: &V) -> Result<()> {
    Ok(fs::write(path, serde_json::to_vec_pretty(v)?)?)
}
pub fn paths(p: impl AsRef<Path>) -> Result<Vec<PathBuf>> {
    let mut files = fs::read_dir(p)?
        .map(|e| e.map(|e| e.path()))
        .collect::<std::io::Result<Vec<_>>>()?;
    files.sort();
    Ok(files)
}
pub fn copy(from: &Path, to: &Path) -> Result<()> {
    fs::create_dir_all(to)?;
    for p in paths(from)? {
        let dest = to.join(p.file_name().unwrap());
        if p.is_dir() {
            copy(&p, &dest)?
        } else {
            fs::copy(p, dest)?;
        }
    }
    Ok(())
}
pub fn clean(text: &str) -> String {
    let mut s = text.to_owned();
    let key = "HOME";
    if let Ok(value) = std::env::var(key)
        && value.len() > 2
    {
        s = s.replace(&value, &format!("${key}"));
    }
    s
}
pub fn hash(b: impl AsRef<[u8]>) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn inventory(root: &Path, p: &Path, out: &mut BTreeMap<String, String>) -> Result<()> {
    for file in paths(p)? {
        ensure!(!file.is_symlink(), "unexpected symlink");
        if file.is_dir() {
            inventory(root, &file, out)?
        } else if file != root.join("checksums.json") {
            out.insert(
                file.strip_prefix(root)?.display().to_string(),
                hash(fs::read(file)?),
            );
        }
    }
    Ok(())
}
pub fn manifest(p: &Path) -> Result<V> {
    let mut m = BTreeMap::new();
    inventory(p, p, &mut m)?;
    Ok(json!(m))
}
fn command(bin: &str) -> Command {
    let mut c = Command::new(bin);
    if bin == "go" {
        c.env("GOTOOLCHAIN", "local")
            .env("GOPROXY", "off")
            .env("GOWORK", "off")
            .env("GOENV", "off")
            .env("GOFLAGS", "")
            .env("CGO_ENABLED", "0");
    }
    c.env("BLOOD_TOOLCHAIN", "local")
        .env("BLOOD_TOOLCHAIN_AUTO", "0")
        .env("BLOOD_CALLS", "off")
        .env_remove("BLOOD_DB")
        .env("BLOOD_DAEMON", "0")
        .env("RUSTUP_AUTO_INSTALL", "0")
        .env("NO_COLOR", "1")
        .env("CARGO_NET_OFFLINE", "true");
    c
}
fn probe(s: &str) -> Option<String> {
    let mut parts = s.split_whitespace();
    let mut c = command(parts.next()?);
    c.args(parts);
    let out = capture(c, 5).ok()?;
    if out["exit"] != 0 {
        return None;
    }
    Some(clean(out["stdout"].as_str()?.lines().next().unwrap_or("")))
}
pub fn doctor(local: bool) -> V {
    let cpu = fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
    let field = |key: &str| {
        cpu.lines()
            .find(|l| l.starts_with(key))
            .and_then(|l| l.split_once(':'))
            .map(|(_, v)| v.trim())
    };
    let mut tools = json!({});
    for bin in [
        "blood",
        "python3",
        "cargo",
        "rustc",
        "clang",
        "llvm-config",
        "ld",
        "wasm-ld",
        "wasmtime",
        "nix",
        "git",
        "gzip",
        "strip",
    ] {
        tools[bin] = json!(probe(&format!("{bin} --version")))
    }
    tools["zig"] = json!(probe("zig version"));
    tools["go"] = json!(probe("go version"));
    let physical = command("lscpu")
        .arg("-p=CORE,SOCKET")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .filter(|l| !l.starts_with('#'))
                .collect::<std::collections::BTreeSet<_>>()
                .len()
        });
    let memory = fs::read_to_string("/proc/meminfo").ok().and_then(|s| {
        s.lines()
            .find(|l| l.starts_with("MemAvailable"))?
            .split_whitespace()
            .nth(1)?
            .parse::<u64>()
            .ok()
    });
    let disk = command("df")
        .args(["-Pk", "."])
        .output()
        .ok()
        .and_then(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .last()?
                .split_whitespace()
                .nth(3)?
                .parse::<u64>()
                .ok()
        });
    let mut v = json!({
       "schema":1, "os":std::env::consts::OS, "kernel":probe("uname -r"), "arch":std::env::consts::ARCH,
       "cpu":field("model name"), "flags":field("flags"), "logical":std::thread::available_parallelism().ok(),
       "physical":physical, "memory_available_kib":memory, "disk_free_kib":disk,
       "revision":probe("git rev-parse HEAD"), "dirty":probe("git status --porcelain").map(|s|!s.is_empty()),
       "tools":tools, "ci":std::env::var_os("CI").is_some(), "optimized_harness":!cfg!(debug_assertions)
    });
    if local {
        let blood = std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
            .map(|p| p.join("blood"))
            .find(|p| p.is_file());
        v["stdlib"] = json!(blood.as_ref().and_then(|p| {
            [
                p.parent()?.join("std-store"),
                p.parent()?.parent()?.join("std-store"),
            ]
            .into_iter()
            .find(|p| p.exists())
        }));
        v["blood_path"] = json!(blood);
        v["requirements"] = json!({"rust":["rustc","cargo"],"experiments":["blood 0.0.23","clang"],"go":["go >= 1.23"],"python":["python3 >= 3.10"],"zig":["zig 0.17.1"],"optional":["wasmtime","wasm-ld","strip","nix"],"provision":"nix develop or make setup"});
    }
    v
}
pub struct Run {
    pub dir: PathBuf,
    pub tmp: tempfile::TempDir,
    pub rows: Vec<V>,
    pub answer: V,
    pub timeout: u64,
    blood_ready: bool,
    query_profile: bool,
    log_error: Option<std::io::Error>,
    pub trial: Option<(String, u32, bool)>,
}
impl Run {
    pub fn blood_ready(&self) -> bool {
        self.blood_ready
    }
    pub fn new(a: &Args) -> Result<Self> {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?;
        let id = format!("{}-{}", now.as_nanos(), std::process::id());
        let dir = a.output.join(&id);
        fs::create_dir_all(&a.output)?;
        fs::create_dir(&dir)?;
        let mut config = json!(a);
        config["output"] = json!(".");
        config["scenario"] = json!(
            a.scenario
                .as_ref()
                .and_then(|p| p.file_name())
                .and_then(|x| x.to_str())
        );
        let mut inputs = BTreeMap::new();
        if a.word(0) == "study" {
            inventory(Path::new(""), Path::new("studies"), &mut inputs)?;
        }
        if let Some(p) = &a.scenario {
            inputs.insert("custom-scenario".into(), hash(fs::read(p)?));
        }
        let definition = match a.word(0) {
            "study" => read("studies/BW-002/study.json")?,
            "bench" => read("benchmarks/suites.json")?,
            "experiments" => experiments::list("")?,
            "eval" => {
                json!("Can the simulated response satisfy the public and evaluator fixtures?")
            }
            _ => json!("Does the history satisfy Operation Soft Serve protocol 1?"),
        };
        for name in [
            "experiments",
            "src",
            "workloads",
            "evaluations",
            "benchmarks",
            "schemas",
        ] {
            inventory(Path::new(""), Path::new(name), &mut inputs)?
        }
        for name in [
            "Cargo.lock",
            "Cargo.toml",
            "flake.lock",
            "flake.nix",
            "nix/blood.nix",
            "nix/wasmtime.nix",
            "rust-toolchain.toml",
        ] {
            inputs.insert(name.into(), hash(fs::read(name)?));
        }
        write(
            dir.join("metadata.json"),
            &json!({"schema":1,"id":id,"utc_unix_seconds":now.as_secs(),"config":config,"definition":definition,"inputs":inputs,"simulated":a.word(0)=="eval","cache":"fresh temporary root per run, see docs/benchmarks.md"}),
        )?;
        let mut env = doctor(false);
        if a.word(0) == "study" {
            env["hardware_profile"] = json!(a.pressure.hardware);
            env["affinity"] = json!(fs::read_to_string("/proc/self/status").ok().and_then(|s| {
                s.lines().find_map(|l| {
                    l.strip_prefix("Cpus_allowed_list:")
                        .map(|v| v.trim().to_string())
                })
            }));
            let mut cmd = command("stat");
            cmd.args(["-f", "-c", "%T"]).arg(std::env::temp_dir());
            if let Ok(o) = cmd.output()
                && o.status.success()
            {
                env["filesystem"] = json!(String::from_utf8_lossy(&o.stdout).trim());
            }
        }
        let blood_ready = env["tools"]["blood"]
            .as_str()
            .is_some_and(|s| s.starts_with("blood 0.0.23 "));
        write(dir.join("environment.json"), &env)?;
        Ok(Self {
            dir,
            tmp: tempfile::tempdir()?,
            rows: vec![],
            answer: json!({"id":id}),
            timeout: a.timeout,
            blood_ready,
            query_profile: a.pressure.query_profile,
            trial: None,
            log_error: None,
        })
    }
    pub fn push(&mut self, mut v: V) {
        if let Some((suite, i, warm)) = &self.trial {
            v["iteration"] = json!(i);
            v["warmup"] = json!(warm);
            v["suite"] = json!(suite)
        }
        self.rows.push(v);
        if let Err(e) = self.flush() {
            self.log_error = Some(e)
        }
    }
    fn flush(&self) -> std::io::Result<()> {
        let mut file = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.dir.join("measurements.jsonl"))?;
        writeln!(file, "{}", self.rows.last().unwrap())
    }
    pub fn note(&mut self, name: &str, status: &str, data: V) {
        self.push(json!({"name":name,"status":status,"data":data}))
    }
    pub fn exec(&self, name: &str, cwd: &Path, args: &[&str], cache: &Path) -> Result<V> {
        if args[0] == "blood" && !self.blood_ready {
            return Ok(
                json!({"name":name,"status":"blocked","exit":null,"stdout":"","stderr":"Blood 0.0.23 required, enter nix develop or run make setup"}),
            );
        }
        let mut c = command(args[0]);
        fs::create_dir_all(cache)?;
        c.current_dir(cwd)
            .args(&args[1..])
            .env("BLOOD_CACHE_DIR", cache)
            .env("CARGO_TARGET_DIR", cache.join("target"))
            .process_group(0);
        if args[0] == "zig" {
            c.env("ZIG_GLOBAL_CACHE_DIR", cache.join("zig-global"))
                .env("ZIG_LOCAL_CACHE_DIR", cache.join("zig-local"));
        }
        if args[0] == "go" {
            c.env("GOCACHE", cache.join("go"));
        }
        if self.trial.as_ref().is_some_and(|t| t.0 == "BW-002") {
            for key in [
                "RUSTC_WRAPPER",
                "RUSTC_WORKSPACE_WRAPPER",
                "RUSTFLAGS",
                "CARGO_ENCODED_RUSTFLAGS",
                "CARGO_INCREMENTAL",
                "CARGO_BUILD_JOBS",
                "CARGO_BUILD_TARGET_DIR",
                "CARGO_BUILD_BUILD_DIR",
                "BLOOD_QUERY_PROFILE",
                "BLOOD_OBJ_CACHE",
                "BLOOD_PKG_CACHE",
                "BLOOD_NO_VERDICT_CACHE",
                "BLOOD_TEST_VM",
                "BLOOD_TEST_PROFILE",
                "BLOOD_TEST_ALL_REACHING",
            ] {
                c.env_remove(key);
            }
            if self.query_profile && args[0] == "blood" {
                c.env("BLOOD_QUERY_PROFILE", "1");
            }
            c.env("CARGO_BUILD_BUILD_DIR", cache.join("target"));
        }
        let mut row = capture(c, self.timeout)?;
        row["name"] = json!(name);
        row["argv"] = json!(args);
        let scrub = |s: &str| clean(&s.replace(self.tmp.path().to_str().unwrap(), "$RUN"));
        for key in ["stdout", "stderr"] {
            row[key] = json!(scrub(row[key].as_str().unwrap_or_default()))
        }
        row["argv"] = serde_json::from_str(&scrub(&row["argv"].to_string()))?;
        Ok(row)
    }
    pub fn finish(&mut self, a: &Args) -> Result<bool> {
        if let Some(e) = self.log_error.take() {
            return Err(e.into());
        }
        let bad: Vec<_> = self
            .rows
            .iter()
            .filter(|r| r["status"] != "passed")
            .collect();
        let summary = bench::summary(&self.rows);
        let doc = json!({"metadata":read(self.dir.join("metadata.json"))?,"environment":read(self.dir.join("environment.json"))?,"summary":summary,"observations":self.rows,"failures":bad.len()});
        write(self.dir.join("summary.json"), &summary)?;
        fs::write(self.dir.join("report.md"), markdown(&doc))?;
        if a.word(0) == "study" {
            pressure::report::artifacts(&doc, &self.dir)?;
        }
        write(self.dir.join("checksums.json"), &manifest(&self.dir)?)?;
        eprintln!(
            "{} observations, {} unsuccessful. Bundle {}",
            self.rows.len(),
            bad.len(),
            self.dir.display()
        );
        for r in &bad {
            let detail = if r["data"].is_null() {
                &r["stderr"]
            } else {
                &r["data"]
            };
            eprintln!("{} {} {}", r["name"], r["status"], detail)
        }
        if a.word(0) == "bench" {
            self.answer["summary"] = summary
        }
        if bad.iter().any(|r| r["status"] == "infrastructure_error") {
            bail!("infrastructure error, inspect bundle")
        }
        Ok(bad.is_empty() && !self.rows.is_empty())
    }
}
fn capture(mut cmd: Command, timeout: u64) -> Result<V> {
    ensure!(!STOP.load(Ordering::Relaxed), "interrupted");
    let out = tempfile::tempfile()?;
    let err = tempfile::tempfile()?;
    cmd.stdout(out.try_clone()?)
        .stderr(err.try_clone()?)
        .stdin(Stdio::null())
        .process_group(0);
    let t = Instant::now();
    let child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            return Ok(
                json!({"status":if e.kind()==std::io::ErrorKind::NotFound{"blocked"}else{"infrastructure_error"},"stderr":e.to_string(),"exit":null}),
            );
        }
    };
    let mut usage = std::mem::MaybeUninit::<libc::rusage>::zeroed();
    let mut raw = 0;
    let mut first = None;
    let mut relevant = None;
    let diagnostic = cmd
        .get_args()
        .any(|arg| arg == "--message-format=json" || arg == "--json")
        && cmd.get_args().any(|arg| arg == "check");
    let mut checked = 0;
    let pid = child.id() as libc::pid_t;
    let status = loop {
        // wait4 returns accounting for this child, independent of prior trials.
        let got = unsafe { libc::wait4(pid, &mut raw, libc::WNOHANG, usage.as_mut_ptr()) };
        if got < 0 {
            let err = std::io::Error::last_os_error();
            if err.kind() == std::io::ErrorKind::Interrupted {
                continue;
            }
            return Err(err.into());
        }
        if first.is_none() && (out.metadata()?.len() > 0 || err.metadata()?.len() > 0) {
            first = Some(t.elapsed().as_nanos())
        }
        if diagnostic && relevant.is_none() && first.is_some() {
            use std::os::unix::fs::FileExt;
            let mut buf = [0; 8192];
            while let Ok(n) = out.read_at(&mut buf, checked) {
                if n == 0 {
                    break;
                }
                let chunk = String::from_utf8_lossy(&buf[..n]);
                if [
                    "E0308",
                    "E0425",
                    "E0061",
                    "rejected type_mismatch:",
                    "rejected unbound_name:",
                    "rejected argument_arity_mismatch:",
                ]
                .iter()
                .any(|code| chunk.contains(code))
                {
                    relevant = Some(t.elapsed().as_nanos());
                    break;
                }
                checked += n.saturating_sub(48) as u64;
                if n < buf.len() {
                    break;
                }
            }
        }
        if got == pid {
            break Some(std::process::ExitStatus::from_raw(raw));
        }
        if STOP.load(Ordering::Relaxed) || t.elapsed().as_secs() >= timeout {
            break None;
        }
        std::thread::sleep(Duration::from_micros(500))
    };
    let ns = t.elapsed().as_nanos();
    // The child starts a private Unix process group. Stop descendants on exit too.
    unsafe {
        libc::kill(-(child.id() as i32), libc::SIGKILL);
    }
    if status.is_none() {
        while unsafe { libc::wait4(pid, &mut raw, 0, usage.as_mut_ptr()) } < 0 {
            let err = std::io::Error::last_os_error();
            if err.kind() != std::io::ErrorKind::Interrupted {
                return Err(err.into());
            }
        }
    }
    // The successful wait above initialized the structure.
    let usage = unsafe { usage.assume_init() };
    let cpu = |t: libc::timeval| t.tv_sec as u64 * 1_000_000_000 + t.tv_usec as u64 * 1000;
    let rss = usage.ru_maxrss as u64 * if cfg!(target_os = "macos") { 1 } else { 1024 };
    fn contents(mut f: fs::File) -> Result<String> {
        use std::io::{Read, Seek};
        f.rewind()?;
        let mut b = vec![];
        f.read_to_end(&mut b)?;
        Ok(String::from_utf8_lossy(&b).into_owned())
    }
    Ok(
        json!({"status":match status{None if STOP.load(Ordering::Relaxed)=>"interrupted",None=>"timed_out",Some(s) if s.success()=>"passed",_=>"failed"},"elapsed_ns":ns,"user_ns":cpu(usage.ru_utime),"system_ns":cpu(usage.ru_stime),"peak_rss_bytes":rss,"first_output_ns":first,"diagnostic_token_ns":relevant,"exit":status.and_then(|s|s.code()),"signal":status.and_then(|s|s.signal()),"stdout":contents(out)?,"stderr":contents(err)?}),
    )
}
pub fn check(row: &mut V, ok: bool) {
    if !ok && row["status"] == "passed" {
        row["status"] = json!("failed")
    }
    row["validated"] = json!(ok && row["status"] == "passed")
}
pub fn parsed(row: &V) -> V {
    serde_json::from_str(row["stdout"].as_str().unwrap_or("")).unwrap_or(V::Null)
}
fn markdown(doc: &V) -> String {
    if doc["metadata"]["definition"]["id"] == "BW-002" {
        return pressure::report::markdown(doc);
    }
    let m = &doc["metadata"];
    let c = &m["config"];
    let mut s = format!(
        "# Bloodwork {}\n\nCommand and configuration\n\n```json\n{c}\n```\n\nEnvironment\n\n```json\n{}\n```\n\nUnsuccessful observations {}. See measurements.jsonl and metadata.json for raw streams, hashes and order. Times include process launch and polling. Missing samples are unavailable. No significance inferred.\n\n| Observation | Status | ns |\n|---|---|---:|\n",
        m["id"], doc["environment"], doc["failures"]
    );
    for r in doc["observations"].as_array().unwrap() {
        s += &format!(
            "| {} | {} | {} |\n",
            r["name"], r["status"], r["elapsed_ns"]
        )
    }
    let mut cmd = if doc["environment"]["optimized_harness"] == true {
        String::from("cargo run --release --locked --offline --")
    } else {
        String::from("cargo run --locked --offline --")
    };
    for part in c["command"].as_array().unwrap() {
        cmd.push(' ');
        cmd.push_str(part.as_str().unwrap())
    }
    for flag in [
        "language",
        "suite",
        "seed",
        "iterations",
        "warmup",
        "generate",
        "timeout",
    ] {
        if !c[flag].is_null() {
            cmd += &format!(" --{flag} {}", c[flag].to_string().trim_matches('"'))
        }
    }
    for flag in ["all", "trace", "smoke"] {
        if c[flag] == true {
            cmd += &format!(" --{flag}")
        }
    }
    if !c["scenario"].is_null() {
        cmd += " --scenario case-0.json"
    }
    s += &format!(
        "\n## Definition and reproduction\n\nSimulated evaluation {}. CI observation {}. See docs/methodology.md and docs/benchmarks.md.\n\n```sh\n{cmd}\n```\n\n```json\n{}\n```\n",
        m["simulated"], doc["environment"]["ci"], m["definition"]
    );
    s + &format!(
        "\n## Validated samples\n\n```json\n{}\n```\n",
        doc["summary"]
    )
}
pub fn load(p: &Path) -> Result<V> {
    ensure!(
        manifest(p)? == read(p.join("checksums.json"))?,
        "integrity mismatch"
    );
    let rows = fs::read_to_string(p.join("measurements.jsonl"))?
        .lines()
        .map(serde_json::from_str::<V>)
        .collect::<Result<Vec<_>, _>>()?;
    let m = read(p.join("metadata.json"))?;
    ensure!(
        m["schema"] == 1
            && m["config"]["command"]
                .as_array()
                .is_some_and(|v| !v.is_empty() && v.iter().all(V::is_string))
            && m["inputs"].is_object()
            && m["id"].as_str() == p.file_name().and_then(|name| name.to_str())
            && p.join("report.md").is_file()
            && !rows.is_empty()
            && rows.iter().all(|r| r["name"].is_string()
                && matches!(
                    r["status"].as_str(),
                    Some(
                        "passed"
                            | "failed"
                            | "timed_out"
                            | "blocked"
                            | "infrastructure_error"
                            | "interrupted"
                            | "unsupported"
                            | "skipped"
                    )
                )),
        "invalid bundle"
    );
    let summary = read(p.join("summary.json"))?;
    ensure!(summary == bench::summary(&rows), "summary mismatch");
    Ok(
        json!({"metadata":m,"environment":read(p.join("environment.json"))?,"summary":summary,"observations":rows,"failures":rows.iter().filter(|r|r["status"]!="passed").count()}),
    )
}
pub fn display(a: &Args) -> Result<bool> {
    if a.word(1) == "list" && !a.output.exists() {
        return Ok(true);
    }
    let mut ids: Vec<_> = paths(&a.output)?
        .into_iter()
        .filter(|p| p.join("metadata.json").exists())
        .collect();
    ids.sort();
    if a.word(1) == "list" {
        for p in ids {
            println!("{}", p.file_name().unwrap().to_string_lossy())
        }
        return Ok(true);
    }
    let get = |id: &str| -> Result<V> {
        ensure!(
            !id.is_empty() && id.chars().all(|x| x.is_ascii_digit() || x == '-'),
            "invalid run id"
        );
        load(&a.output.join(id))
    };
    if a.word(0) == "report" {
        let doc = if a.word(1) == "latest" {
            load(ids.last().context("no results")?)?
        } else {
            get(a.word(1))?
        };
        println!(
            "{}",
            if a.json || a.format == "json" {
                doc.to_string()
            } else {
                markdown(&doc)
            }
        );
    } else {
        let x = get(a.word(2))?;
        match a.word(1) {
            "verify" => println!("verified"),
            "show" => println!("{x}"),
            "compare" => {
                let y = get(a.word(3))?;
                ensure!(
                    x["metadata"]["inputs"] == y["metadata"]["inputs"]
                        && x["metadata"]["config"] == y["metadata"]["config"],
                    "incompatible definitions or configuration"
                );
                if x["environment"] != y["environment"] {
                    eprintln!("warning: environment differs")
                }
                println!(
                    "{}",
                    json!({"a":x["summary"],"b":y["summary"],"failures":[x["failures"],y["failures"]]})
                )
            }
            _ => bail!("invalid results command"),
        }
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn failures() {
        let mut cmd = Command::new("sh");
        cmd.args(["-c", "printf invalid; printf detail >&2; exit 7"]);
        let r = capture(cmd, 2).unwrap();
        assert_eq!(r["exit"], 7);
        assert_eq!(r["stderr"], "detail");
        assert!(parsed(&r).is_null());
        assert_eq!(
            capture(Command::new("missing-bw-fixture"), 1).unwrap()["status"],
            "blocked"
        );
        let mut r = json!({"status":"passed"});
        check(&mut r, false);
        assert_eq!(r["status"], "failed")
    }
    #[test]
    fn timeout() {
        let mut cmd = Command::new("sh");
        cmd.args(["-c", "sleep 20 & wait"]);
        let r = capture(cmd, 1).unwrap();
        assert_eq!(r["status"], "timed_out");
    }
}
