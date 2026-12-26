use super::*;
fn grade(cases: &[V], answers: &[V]) -> Result<f64> {
    ensure!(
        !cases.is_empty() && cases.len() == answers.len(),
        "wrong number of responses"
    );
    let passed = cases
        .iter()
        .zip(answers)
        .filter(|(c, v)| c.get("output") == Some(*v))
        .count();
    Ok(passed as f64 / cases.len() as f64)
}
pub fn run(a: &Args, r: &mut Run) -> Result<()> {
    let id = a.word(2);
    ensure!(
        !id.is_empty()
            && id
                .bytes()
                .all(|x| x.is_ascii_lowercase() || x.is_ascii_digit() || x == b'-'),
        "invalid task id"
    );
    let task = read(format!("evaluations/tasks/{id}.json"))?;
    ensure!(task["id"] == id, "wrong task");
    let p = r.dir.join("workspace");
    fs::create_dir(&p)?;
    write(p.join("task.json"), &task)?;
    if task["spec"] == true {
        fs::copy("workloads/icecream/SPEC.md", p.join("SPEC.md"))?;
        fs::copy("schemas/scenario.json", p.join("scenario.json"))?;
    }
    let schema = read("schemas/evaluation.json")?;
    let mut record = json!({});
    for key in schema["properties"].as_object().unwrap().keys() {
        record[key] = V::Null
    }
    record["schema"] = json!(1);
    record["simulated"] = json!(true);
    record["task"] = json!(id);
    record["language"] = json!(a.language.as_deref().unwrap_or("blood"));
    record["condition"] = json!("A");
    record["wall_budget_s"] = task["limits"]["timeout_s"].clone();
    r.note(
        "prepare",
        "passed",
        json!({"workspace":"workspace","task_sha256":hash(fs::read(p.join("task.json"))?)}),
    );
    if a.word(1) == "dry-run" {
        let hidden = read(format!("evaluations/acceptance/{id}.json"))?;
        let answers = read(format!("evaluations/mock/{id}.json"))?;
        let answers = answers.as_array().context("invalid mock")?;
        let public = task["public"].as_array().context("public cases")?;
        ensure!(answers.len() >= public.len(), "missing public responses");
        let (first, rest) = answers.split_at(public.len());
        let pub_rate = grade(public, first)?;
        let rate = grade(hidden.as_array().context("acceptance cases")?, rest)?;
        let ok = rate == 1.0 && pub_rate == 1.0;
        record["harness"] = json!("fixture-v1");
        record["correct"] = json!(ok);
        record["acceptance_rate"] = json!(rate);
        write(r.dir.join("responses.json"), &json!(answers))?;
        r.note(
            "simulated",
            if ok { "passed" } else { "failed" },
            json!({"acceptance":rate,"public":pub_rate}),
        );
    }
    write(r.dir.join("evaluation.json"), &record)?;
    r.answer["evaluation"] = record;
    Ok(())
}
#[test]
fn grade_rejects_missing_or_wrong() {
    assert!(grade(&[json!({})], &[]).is_err());
    assert_eq!(grade(&[json!({"output":2})], &[json!(1)]).unwrap(), 0.);
}
