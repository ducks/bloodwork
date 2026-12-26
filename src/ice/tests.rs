use super::*;
fn case(index: usize) -> Scenario {
    Scenario::parse(&fs::read(&fixtures().unwrap()[index - 1]).unwrap()).unwrap()
}
fn result(i: usize) -> V {
    let s = case(i);
    validate(&s, &schedule(&s)).unwrap()
}
#[test]
fn fixed_and_generated() {
    for i in 1..=fixtures().unwrap().len() {
        result(i);
    }
    for seed in 0..400 {
        let s = generate(seed, 7, seed % 4, true);
        let h = schedule(&s);
        validate(&s, &h).unwrap();
        assert_eq!(h, schedule(&s))
    }
}
#[test]
fn manually_derived() {
    let single = result(1);
    assert_eq!(single["metrics"]["latency_ms"]["mean"], json!([3, 1]));
    assert_eq!(single["stale"], 1);
    assert_eq!(single["final_ms"], 5);
    assert_eq!(result(3)["dispatches"][0]["order"], 8);
    assert_eq!(result(4)["final_ms"], 8);
    assert_eq!(result(5)["final_ms"], 14);
    assert_eq!(result(6)["final_ms"], 5);
    assert_eq!(result(7)["termination"], "stalled");
    assert_eq!(result(10)["metrics"]["timeouts"], 2);
    assert_eq!(result(12)["metrics"]["failed"], 1);
    assert_eq!(result(13)["metrics"]["accepted"], 1);
    assert_eq!(result(14)["metrics"]["delivered"], 1);
    assert_eq!(result(15)["completions"][0]["generation"], 2);
    assert_eq!(result(16)["metrics"]["cancelled"], 1);
    assert_eq!(result(17)["stale"], 3);
    assert_eq!(result(18)["metrics"]["timeouts"], 0);
    assert_eq!(result(19)["metrics"]["throughput_per_second"], V::Null);
    assert_eq!(result(23)["metrics"]["delivered"], 2);
    assert_eq!(result(24)["trace"][1]["outcome"], "conflict");
    assert_eq!(result(26)["metrics"]["active"], 2);
    assert_eq!(result(27)["termination"], "event_limit");
    assert_eq!(result(28)["completions"][0]["order"], 2);
}
#[test]
fn invalid_input() {
    for (field, bad) in [
        ("version", json!(2)),
        ("max_attempts", json!(0)),
        ("events", json!([])),
        ("timeout_ms", json!(-1)),
        ("unknown", json!(1)),
    ] {
        let mut s = json!(case(1));
        s[field] = bad;
        if field == "events" {
            s[field] = json!([event(1, "fail", 2, 0)])
        }
        assert!(Scenario::parse(s.to_string().as_bytes()).is_err())
    }
}
#[test]
fn transient_mutations() {
    let s = case(3);
    let mut h = schedule(&s);
    h.trace[3].event.id = 2;
    assert!(validate(&s, &h).is_err());
    let s = case(15);
    let mut h = schedule(&s);
    h.trace
        .iter_mut()
        .find(|r| r.outcome == "stale")
        .unwrap()
        .outcome = "delivered".into();
    assert!(validate(&s, &h).is_err());
    let mut h = schedule(&s);
    h.trace.pop();
    assert!(validate(&s, &h).is_err());
}
#[test]
fn quantiles() {
    use replay::stats;
    assert_eq!(stats(vec![])["mean"], V::Null);
    for (v, m) in [
        (vec![1], 1),
        (vec![2, 1], 1),
        (vec![5; 8], 5),
        (vec![3, 2, 1], 2),
        (vec![2, 3, 4, 9], 3),
    ] {
        assert_eq!(stats(v)["median"], m)
    }
    let mut values: Vec<u64> = (1..=99).collect();
    values.push(10000000000);
    let s = stats(values);
    assert_eq!(s["p95"], 95);
    assert_eq!(s["p99"], 99)
}
#[test]
fn bounded() {
    let proof = model::explore().unwrap();
    assert_eq!(proof["states"], 23);
    assert_eq!(proof["transitions"], 25)
}
#[test]
fn lost_work() {
    let mut m = result(26)["metrics"].clone();
    assert_eq!(account(&m)["lost"], 0);
    m["active"] = json!(1);
    assert_eq!(account(&m)["lost"], 1)
}
