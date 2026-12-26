use super::*;
#[derive(Serialize)]
struct Order {
    id: u64,
    accepted_at: u64,
    sequence: usize,
    duration_ms: u64,
    status: &'static str,
    attempts: u64,
    assigned: u64,
    first_dispatch: Option<u64>,
    ended: Option<u64>,
}
#[derive(Serialize)]
struct Drone {
    id: u64,
    status: &'static str,
    active: u64,
    generation: u64,
}
fn ratio(n: u64, d: u64) -> V {
    if d == 0 { V::Null } else { json!([n, d]) }
}
pub(super) fn stats(mut values: Vec<u64>) -> V {
    values.sort_unstable();
    let q = |p: usize| {
        if values.is_empty() {
            V::Null
        } else {
            json!(values[(values.len() * p).div_ceil(100) - 1])
        }
    };
    json!({"mean":ratio(values.iter().sum(),values.len() as u64),"median":q(50),"p95":q(95),"p99":q(99)})
}
// Reconstruct obligations from input and observed assignments, independently of heap and queue.
pub(super) fn observe(s: &Scenario, h: &History) -> Result<V> {
    let mut orders: Vec<Order> = vec![];
    let mut fleet: Vec<_> = (1..=s.drones)
        .map(|id| Drone {
            id,
            status: "idle",
            active: 0,
            generation: 0,
        })
        .collect();
    let mut due = s.events.clone();
    let mut dispatches = vec![];
    let mut completed = vec![];
    let mut broken = vec![];
    let (mut time, mut count, mut stale, mut busy, mut timeouts, mut max_q) = (0, 0, 0, 0, 0, 0);
    let mut records = h.trace.iter();
    let reason = loop {
        let next = due
            .iter()
            .enumerate()
            .min_by_key(|(_, e)| {
                (
                    e.at_ms,
                    match e.kind.as_str() {
                        "fail" => 0,
                        "complete" => 1,
                        "timeout" => 2,
                        "submit" => 3,
                        "cancel" => 4,
                        _ => 5,
                    },
                )
            })
            .map(|(i, _)| i);
        let waiting = orders.iter().position(|o| o.status == "placed");
        let idle = fleet.iter().position(|d| d.status == "idle");
        let index = h.trace.len() - records.len();
        max_q = max_q.max(orders.iter().filter(|o| o.status == "placed").count());
        let active = fleet.iter().filter(|d| d.status == "delivering").count() as u64;
        if next.is_none_or(|i| due[i].at_ms > time)
            && let (Some(j), Some(k)) = (waiting, idle)
        {
            let o = &mut orders[j];
            let d = &mut fleet[k];
            let rec = records.next().context("missing dispatch")?;
            let want = event(time, "dispatch", o.id, d.id);
            ensure!(
                rec.event == want && rec.outcome == "dispatched",
                "trace {index} FIFO or ownership violation, expected {want:?}, got {rec:?}"
            );
            ensure!(
                o.attempts < s.max_attempts && d.active == 0 && o.assigned == 0,
                "illegal assignment"
            );
            d.active = o.id;
            d.generation += 1;
            d.status = "delivering";
            o.attempts += 1;
            o.assigned = d.id;
            o.status = "dispatched";
            o.first_dispatch.get_or_insert(time);
            dispatches
                .push(json!({"at_ms":time,"order":o.id,"drone":d.id,"generation":d.generation}));
            due.push(event(time + o.duration_ms, "complete", d.id, d.generation));
            due.push(event(time + s.timeout_ms, "timeout", d.id, d.generation));
            continue;
        }
        let Some(i) = next else {
            break if waiting.is_some() {
                "stalled"
            } else {
                "exhausted"
            };
        };
        let e = due.remove(i);
        if e.at_ms > s.until_ms {
            busy += (s.until_ms - time) * active;
            time = s.until_ms;
            break "until";
        }
        if count == s.max_events {
            break "event_limit";
        }
        let rec = records
            .next()
            .with_context(|| format!("missing event {index} {e:?}"))?;
        ensure!(
            rec.event == e && e.at_ms >= time,
            "trace {index} expected {e:?}, got {rec:?}"
        );
        count += 1;
        busy += (e.at_ms - time) * active;
        time = e.at_ms;
        let expected = match e.kind.as_str() {
            "submit" => {
                if let Some(o) = orders.iter().find(|o| o.id == e.id) {
                    if o.duration_ms != e.value {
                        "conflict"
                    } else {
                        "duplicate"
                    }
                } else {
                    orders.push(Order {
                        id: e.id,
                        accepted_at: time,
                        sequence: orders.len() + 1,
                        duration_ms: e.value,
                        status: "placed",
                        attempts: 0,
                        assigned: 0,
                        first_dispatch: None,
                        ended: None,
                    });
                    "accepted"
                }
            }
            "cancel" => {
                if let Some(o) = orders
                    .iter_mut()
                    .find(|o| o.id == e.id && o.status == "placed")
                {
                    o.status = "cancelled";
                    o.ended = Some(time);
                    "cancelled"
                } else {
                    "ignored"
                }
            }
            kind => {
                let d = &mut fleet[e.id as usize - 1];
                if kind == "recover" {
                    if d.status == "offline" {
                        d.status = "idle";
                        "idle"
                    } else {
                        "ignored"
                    }
                } else if kind != "fail" && (d.active == 0 || d.generation != e.value) {
                    stale += 1;
                    "stale"
                } else if d.status == "offline" {
                    "ignored"
                } else {
                    d.status = if kind == "fail" { "offline" } else { "idle" };
                    if d.active == 0 {
                        "offline"
                    } else {
                        let o = orders
                            .iter_mut()
                            .find(|o| o.id == d.active)
                            .context("lost assignment")?;
                        ensure!(
                            o.status == "dispatched" && o.assigned == d.id,
                            "terminal or orphan order"
                        );
                        d.active = 0;
                        o.assigned = 0;
                        let item = json!({"at_ms":time,"order":o.id,"drone":d.id,"generation":d.generation,"cause":kind});
                        if kind == "complete" {
                            completed.push(item);
                            o.status = "delivered";
                            o.ended = Some(time);
                            "delivered"
                        } else {
                            broken.push(item);
                            timeouts += u64::from(kind == "timeout");
                            if o.attempts < s.max_attempts {
                                o.status = "placed";
                                "retry"
                            } else {
                                o.status = "failed";
                                o.ended = Some(time);
                                "failed"
                            }
                        }
                    }
                }
            }
        };
        ensure!(
            rec.outcome == expected,
            "trace {index} expected {expected}, got {rec:?}"
        );
    };
    ensure!(
        records.next().is_none() && reason == h.termination && time == h.final_ms,
        "extra events or wrong termination, expected {reason} at {time}"
    );
    let n = |state: &str| orders.iter().filter(|o| o.status == state).count();
    let pending: Vec<_> = orders
        .iter()
        .filter(|o| o.ended.is_none())
        .map(|o| o.id)
        .collect();
    let waits: Vec<_> = orders
        .iter()
        .filter_map(|o| o.first_dispatch.map(|t| t - o.accepted_at))
        .collect();
    let latency = orders
        .iter()
        .filter(|o| o.status == "delivered")
        .map(|o| o.ended.unwrap() - o.accepted_at)
        .collect();
    ensure!(
        orders.len() == pending.len() + completed.len() + n("cancelled") + n("failed")
            && pending.len() == n("placed") + n("dispatched")
            && dispatches.len() == completed.len() + broken.len() + n("dispatched"),
        "conservation violated"
    );
    let metrics = json!({
       "accepted":orders.len(),"dispatched":waits.len(),"delivered":completed.len(),
       "failed":n("failed"),"cancelled":n("cancelled"),"pending":pending.len(),
       "active":n("dispatched"),"attempts":dispatches.len(),"retries":dispatches.len()-waits.len(),
       "timeouts":timeouts,"queue_depth":n("placed"),"max_queue_depth":max_q,
       "wait_ms":stats(waits),"latency_ms":stats(latency),
       "throughput_per_second":ratio(completed.len() as u64*1000,time),
       "utilization":ratio(busy,time*s.drones)
    });
    for (key, observed) in [("wait_ms", &h.wait_ranks), ("latency_ms", &h.latency_ranks)] {
        let expected: Vec<_> = ["median", "p95", "p99"]
            .iter()
            .filter_map(|p| metrics[key][*p].as_u64())
            .collect();
        ensure!(
            &expected == observed,
            "{key} nearest ranks expected {expected:?}, got {observed:?}"
        );
    }
    Ok(
        json!({"version":1,"name":s.name,"termination":reason,"final_ms":time,"orders":orders,"drones":fleet,"dispatches":dispatches,"completions":completed,"failed_attempts":broken,"pending":pending,"metrics":metrics,"event_count":count,"stale":stale,"trace":h.trace}),
    )
}
