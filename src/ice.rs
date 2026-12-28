use super::*;
pub mod model;
mod replay;
use std::cmp::Reverse;
use std::collections::{BTreeSet, BinaryHeap};
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(deny_unknown_fields)]
pub struct Event {
    pub at_ms: u64,
    kind: String,
    id: u64,
    pub value: u64,
}
#[derive(Deserialize, Serialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct Scenario {
    version: u64,
    pub name: String,
    drones: u64,
    max_attempts: u64,
    timeout_ms: u64,
    until_ms: u64,
    max_events: u64,
    pub events: Vec<Event>,
}
#[derive(Deserialize, Serialize, PartialEq, Debug)]
pub struct Record {
    event: Event,
    outcome: String,
}
#[derive(Deserialize, Serialize, PartialEq, Debug)]
pub struct History {
    trace: Vec<Record>,
    termination: String,
    final_ms: u64,
    wait_ranks: Vec<u64>,
    latency_ranks: Vec<u64>,
}
fn event(at_ms: u64, k: &str, id: u64, value: u64) -> Event {
    Event {
        at_ms,
        kind: k.into(),
        id,
        value,
    }
}
fn rank(e: &Event) -> usize {
    ["fail", "complete", "timeout", "submit", "cancel", "recover"]
        .iter()
        .position(|k| *k == e.kind)
        .unwrap()
}
impl Scenario {
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        let s: Self = serde_json::from_slice(bytes)?;
        ensure!(
            s.version == 1
                && (1..=80).contains(&s.name.len())
                && s.name
                    .bytes()
                    .all(|x| x.is_ascii_lowercase() || x.is_ascii_digit() || x == b'-'),
            "invalid version or name"
        );
        ensure!(
            s.drones <= 64
                && (1..=8).contains(&s.max_attempts)
                && (1..=1000000).contains(&s.timeout_ms)
                && s.until_ms <= 34000000000
                && (1..=100000).contains(&s.max_events)
                && s.events.len() <= 2000,
            "configuration outside scenario bounds"
        );
        for (i, e) in s.events.iter().enumerate() {
            ensure!(
                e.at_ms <= 1000000000
                    && (1..=1000000).contains(&e.id)
                    && match e.kind.as_str() {
                        "submit" => (1..=1000000).contains(&e.value),
                        "cancel" => e.value == 0,
                        "complete" => e.id <= s.drones && (1..=16000).contains(&e.value),
                        "recover" | "fail" => e.id <= s.drones && e.value == 0,
                        _ => false,
                    },
                "invalid event {i}: {e:?}"
            );
        }
        Ok(s)
    }
}
#[derive(Default)]
struct Pilot {
    offline: bool,
    job: Option<u64>,
    generation: u64,
}
struct Job {
    accepted: u64,
    sequence: usize,
    duration: u64,
    attempts: u64,
}
// A heap orders notifications. The waiting set holds only dispatchable jobs.
pub fn schedule(s: &Scenario) -> History {
    let mut heap = BinaryHeap::new();
    let mut serial = 0;
    let mut enqueue = |q: &mut BinaryHeap<_>, e: Event| {
        serial += 1;
        q.push(Reverse((e.at_ms, rank(&e), serial, e)))
    };
    for e in &s.events {
        enqueue(&mut heap, e.clone())
    }
    let mut fleet = BTreeMap::from_iter((1..=s.drones).map(|i| (i, Pilot::default())));
    let mut jobs = BTreeMap::<u64, Job>::new();
    let mut waiting = BTreeSet::new();
    let mut trace = vec![];
    let mut waits = vec![];
    let mut latency = vec![];
    let mut now = 0;
    let mut count = 0;
    let reason = loop {
        let Some(Reverse((t, _, _, e))) = heap.pop() else {
            break if waiting.is_empty() {
                "exhausted"
            } else {
                "stalled"
            };
        };
        if t > s.until_ms {
            now = s.until_ms;
            break "until";
        }
        if count == s.max_events {
            break "event_limit";
        }
        count += 1;
        now = t;
        let outcome = match e.kind.as_str() {
            "submit" => {
                if let Some(job) = jobs.get(&e.id) {
                    if job.duration == e.value {
                        "duplicate"
                    } else {
                        "conflict"
                    }
                } else {
                    let sequence = jobs.len();
                    jobs.insert(
                        e.id,
                        Job {
                            accepted: now,
                            sequence,
                            duration: e.value,
                            attempts: 0,
                        },
                    );
                    waiting.insert((sequence, e.id));
                    "accepted"
                }
            }
            "cancel" => {
                if jobs
                    .get(&e.id)
                    .is_some_and(|j| waiting.remove(&(j.sequence, e.id)))
                {
                    "cancelled"
                } else {
                    "ignored"
                }
            }
            "recover" => {
                if std::mem::take(&mut fleet.get_mut(&e.id).unwrap().offline) {
                    "idle"
                } else {
                    "ignored"
                }
            }
            k => {
                let d = fleet.get_mut(&e.id).unwrap();
                if k != "fail" && (d.generation != e.value || d.job.is_none()) {
                    "stale"
                } else if d.offline {
                    "ignored"
                } else {
                    d.offline = k == "fail";
                    if let Some(id) = d.job.take() {
                        let j = &jobs[&id];
                        if k == "complete" {
                            latency.push(now - j.accepted);
                            "delivered"
                        } else if j.attempts == s.max_attempts {
                            "failed"
                        } else {
                            waiting.insert((j.sequence, id));
                            "retry"
                        }
                    } else {
                        "offline"
                    }
                }
            }
        };
        trace.push(Record {
            event: e,
            outcome: outcome.into(),
        });
        if heap.peek().is_some_and(|Reverse((next, ..))| *next == now) {
            continue;
        }
        for (&id, d) in fleet
            .iter_mut()
            .filter(|(_, d)| !d.offline && d.job.is_none())
        {
            let Some((_, order)) = waiting.pop_first() else {
                break;
            };
            d.job = Some(order);
            d.generation += 1;
            let job = jobs.get_mut(&order).unwrap();
            if job.attempts == 0 {
                waits.push(now - job.accepted)
            }
            job.attempts += 1;
            trace.push(Record {
                event: event(now, "dispatch", order, id),
                outcome: "dispatched".into(),
            });
            for (k, delay) in [("complete", job.duration), ("timeout", s.timeout_ms)] {
                enqueue(&mut heap, event(now + delay, k, id, d.generation))
            }
        }
    };
    fn ranks(mut samples: Vec<u64>) -> Vec<u64> {
        if samples.is_empty() {
            return vec![];
        }
        samples.sort_unstable();
        [50, 95, 99]
            .map(|p| samples[(samples.len() * p - 1) / 100])
            .to_vec()
    }
    History {
        wait_ranks: ranks(waits),
        latency_ranks: ranks(latency),
        trace,
        termination: reason.into(),
        final_ms: now,
    }
}
pub fn validate(s: &Scenario, h: &History) -> Result<V> {
    replay::observe(s, h)
}
pub fn fixtures() -> Result<Vec<PathBuf>> {
    paths("workloads/icecream/scenarios")
}
pub fn generate(mut seed: u64, n: usize, drones: u64, failures: bool) -> Scenario {
    let mut next = |m: u64| {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (seed >> 32) % m
    };
    let mut events = vec![];
    for id in 1..=n as u64 {
        events.push(event(next(7), "submit", id, 1 + next(8)));
        if failures && drones > 0 {
            let d = 1 + next(drones);
            let t = next(12);
            events.extend([event(t, "fail", d, 0), event(t + next(4), "recover", d, 0)]);
            if next(3) == 0 {
                events.push(event(next(10), "cancel", id, 0))
            }
        }
    }
    Scenario {
        version: 1,
        name: format!("generated-{seed}"),
        drones,
        max_attempts: 2,
        timeout_ms: 6,
        until_ms: 34000000000,
        max_events: 100000,
        events,
    }
}
pub const LANGUAGES: [&str; 5] = ["rust", "blood", "go", "python", "zig"];

pub enum Worker {
    Native(PathBuf),
    Python,
}
impl Worker {
    pub fn command(&self) -> Result<Vec<&str>> {
        Ok(match self {
            Worker::Native(bin) => vec![bin.to_str().context("executable path")?],
            Worker::Python => vec![
                "python3",
                "-I",
                "-B",
                "-S",
                "workloads/icecream/python/worker.py",
            ],
        })
    }
}

pub fn prepare<'a>(r: &mut Run, langs: &[&'a str]) -> Result<BTreeMap<&'a str, Worker>> {
    let mut bins = BTreeMap::new();
    for &lang in langs {
        let p = r.tmp.path().join(format!("soft-{lang}"));
        let path = p.to_str().context("worker path")?;
        let zig_output;
        let args = match lang {
            "rust" => continue,
            "python" => {
                bins.insert(lang, Worker::Python);
                continue;
            }
            "blood" => vec!["blood", "build", "--release", "-o", path],
            "zig" => {
                zig_output = format!("-femit-bin={path}");
                vec![
                    "zig",
                    "build-exe",
                    "main.zig",
                    "-O",
                    "ReleaseSafe",
                    &zig_output,
                ]
            }
            "go" => vec![
                "go",
                "build",
                "-trimpath",
                "-buildvcs=false",
                "-o",
                path,
                ".",
            ],
            _ => bail!("unsupported worker {lang}"),
        };
        let mut row = r.exec(
            &format!("{lang}-build"),
            &Path::new("workloads/icecream").join(lang),
            &args,
            &r.tmp.path().join("compiler"),
        )?;
        check(&mut row, p.is_file());
        if row["validated"] == true {
            bins.insert(lang, Worker::Native(p));
        }
        r.push(row);
    }
    Ok(bins)
}
fn execute_worker(
    r: &Run,
    lang: &str,
    bin: &Worker,
    input: &Path,
    s: &Scenario,
) -> Result<(V, Option<V>)> {
    let mut args = bin.command()?;
    args.push(input.to_str().context("input path")?);
    let mut row = r.exec(
        &format!("{lang}-{}", s.name),
        Path::new("."),
        &args,
        &r.tmp.path().join("runtime"),
    )?;
    row["argv"][args.len() - 1] = json!(input.file_name().and_then(|n| n.to_str()));
    row["input_sha256"] = json!(hash(fs::read(input)?));
    let result = serde_json::from_value::<History>(parsed(&row))
        .map_err(anyhow::Error::from)
        .and_then(|h| validate(s, &h));
    check(&mut row, result.is_ok());
    let output = match result {
        Ok(v) if row["validated"] == true => Some(v),
        Ok(_) => None,
        Err(e) => {
            row["data"] = json!(e.to_string());
            None
        }
    };
    Ok((row, output))
}

// Only reduce reproducible semantic errors from successful processes.
// A crash, malformed JSON or different invariant failure is a different bug.
fn minimize(
    r: &mut Run,
    lang: &str,
    bin: &Worker,
    s: &Scenario,
    i: usize,
    detail: &str,
) -> Result<()> {
    let class = |msg: &str| {
        msg.split_whitespace()
            .filter(|word| word.parse::<usize>().is_err())
            .take(2)
            .collect::<Vec<_>>()
            .join(" ")
    };
    let file = r.tmp.path().join("candidate.json");
    let mut best = s.clone();
    for index in (0..s.events.len()).rev().take(32) {
        let mut candidate = best.clone();
        candidate.events.remove(index);
        write(&file, &json!(candidate))?;
        let (mut row, _) = execute_worker(r, lang, bin, &file, &candidate)?;
        let same = row["exit"] == 0
            && serde_json::from_value::<History>(parsed(&row)).is_ok()
            && row["data"]
                .as_str()
                .is_some_and(|d| class(d) == class(detail));
        row["name"] = json!(format!("{lang}-reduction"));
        row["removed_index"] = json!(index);
        row["same_failure"] = json!(same);
        r.push(row);
        if same {
            best = candidate
        }
    }
    write(r.dir.join(format!("reduced-{i}-{lang}.json")), &json!(best))
}
pub fn run(a: &Args, r: &mut Run) -> Result<()> {
    ensure!(a.word(2) == "icecream", "expected icecream");
    let compare = a.word(1) == "compare";
    let langs = match (compare, a.language.as_deref()) {
        (false, lang) => vec![lang.unwrap_or("rust")],
        (true, Some(lang)) if lang != "rust" => vec!["rust", lang],
        (true, _) => LANGUAGES.to_vec(),
    };
    let bins = prepare(r, &langs)?;
    let mut scenarios = if let Some(path) = &a.scenario {
        vec![path.clone()]
    } else {
        fixtures()?
    };
    if !compare {
        scenarios.truncate(1)
    }
    for i in 0..a.generate {
        let p = r.tmp.path().join(format!("case{i}.json"));
        write(
            &p,
            &json!(generate(
                a.seed.wrapping_add(i.into()),
                6,
                u64::from(i % 3),
                true
            )),
        )?;
        scenarios.push(p)
    }
    let mut matched = 0;
    for (i, p) in scenarios.iter().enumerate() {
        let bytes = fs::read(p)?;
        let s = Scenario::parse(&bytes)?;
        let input = r.dir.join(format!("case-{i}.json"));
        fs::write(&input, &bytes)?;
        let label = &s.name;
        let mut outputs = vec![];
        if langs.contains(&"rust") {
            let h = schedule(&s);
            let v = validate(&s, &h);
            let ok = v.is_ok() && h == schedule(&s);
            r.note(
                &format!("rust-{label}"),
                if ok { "passed" } else { "failed" },
                json!({"input_sha256":hash(&bytes),"error":v.as_ref().err().map(|e|e.to_string())}),
            );
            write(r.dir.join(format!("{i}-rust.json")), &json!(h))?;
            if let Ok(v) = v
                && ok
            {
                write(r.dir.join(format!("result-{i}-rust.json")), &v)?;
                outputs.push(v)
            }
        }
        for (&lang, bin) in &bins {
            let (row, output) = execute_worker(r, lang, bin, &input, &s)?;
            let semantic = row["exit"] == 0
                && output.is_none()
                && serde_json::from_value::<History>(parsed(&row)).is_ok();
            let detail = row["data"].as_str().unwrap_or_default().to_owned();
            r.push(row);
            if let Some(value) = output {
                let mut stable = true;
                if compare {
                    let (mut repeat, replayed) = execute_worker(r, lang, bin, &input, &s)?;
                    repeat["name"] = json!(format!("repeat-{lang}-{label}"));
                    stable = replayed.as_ref() == Some(&value);
                    check(&mut repeat, stable);
                    r.push(repeat);
                }
                write(r.dir.join(format!("result-{i}-{lang}.json")), &value)?;
                if stable {
                    outputs.push(value)
                }
            } else if compare && semantic {
                minimize(r, lang, bin, &s, i, &detail)?
            }
        }
        if compare {
            if outputs.len() == langs.len() && outputs.windows(2).all(|w| w[0] == w[1]) {
                matched += 1
            } else {
                r.note(
                    label,
                    "failed",
                    json!(format!(
                        "replay with bloodwork workloads compare icecream --scenario <bundle>/case-{i}.json"
                    )),
                )
            }
        } else if let Some(mut v) = outputs.pop() {
            if !a.trace {
                v["trace"] = V::Null
            }
            r.answer = v
        }
    }
    if compare {
        r.answer["languages"] = json!(langs);
        r.answer["matched"] = json!(matched);
        r.answer["total"] = json!(scenarios.len())
    }
    Ok(())
}
pub fn verify(r: &mut Run) -> Result<()> {
    for path in fixtures()? {
        let s = Scenario::parse(&fs::read(path)?)?;
        let h = schedule(&s);
        let result = validate(&s, &h)?;
        let baseline = account(&result["metrics"]);
        ensure!(baseline["lost"] == 0, "lost work");
        ensure!(schedule(&s) == h, "non deterministic");
        r.note(&s.name, "passed", baseline)
    }
    let start = Instant::now();
    let mut proof = model::explore()?;
    proof["elapsed_ns"] = json!(start.elapsed().as_nanos());
    r.note("model", "passed", proof.clone());
    r.answer["model"] = proof;
    Ok(())
}

// Compare each outcome with the hypothetical all-accepted, still queued baseline.
fn account(m: &V) -> V {
    let n = |k: &str| m[k].as_i64().unwrap();
    let lost = n("accepted")
        - n("queue_depth")
        - n("active")
        - n("delivered")
        - n("cancelled")
        - n("failed");
    json!({"initial":n("accepted"),"queued":n("queue_depth"),"active":n("active"),"completed":n("delivered"),"cancelled":n("cancelled"),"failed":n("failed"),"lost":lost})
}
#[cfg(test)]
mod tests;
