"""Refresh the reviewed BW-002 extract from verified local campaign exports."""
from pathlib import Path
import json
from statistics import median

RUNS = {
    "baseline": "1798255817449218589-315576",
    "paper-cut": "1798255828844006470-317298",
    "stress-test": "1798255861579204785-321616",
    "triage": "1798255698549943658-291504",
}
result = {"schema": 1, "scope": "Exploratory local pilot, seed 42, Heart, four modules, tmpfs",
          "runs": RUNS, "checks": {}, "sessions": {}, "triage": {}}
for kind, run in RUNS.items():
    root = Path("dist/BW-002") / run
    study = json.loads((root / "study.json").read_text())
    assert study["run"] == run and study["config"]["seed"] == 42
    assert not study["environment"]["ci"]
    result["tools"] = {k: study["environment"]["tools"][k] for k in ("rustc", "cargo", "blood")}
    rows = json.loads((root / "measurements.json").read_text())
    assert all(r["validated"] and r["status"] == "passed" for r in rows)
    for row in rows:
        if row["kind"] != kind or row["warmup"]:
            continue
        lang, op = row["language"], row["operation"]
        if kind == "triage" and row.get("matches_incremental"):
            result["triage"].setdefault(lang, {})[row["edit"]] = row["tests"]
        if row["cache"] != "session":
            continue
        if kind == "stress-test" and op == "check":
            result["sessions"].setdefault(lang, []).append(row["elapsed_ns"])
        if kind in ("baseline", "paper-cut"):
            key = op if kind == "baseline" else row["edit"]
            if kind == "baseline" or op == "check":
                result["checks"].setdefault(key, {}).setdefault(lang, []).append(row["elapsed_ns"])
for series in result["checks"].values():
    for lang, values in series.items():
        assert len(values) == 3
        series[lang] = {"median_ns": median(values), "samples_ns": values}
for values in result["sessions"].values():
    assert len(values) == 100
result["session_unit"] = "ns per check in execution order"
Path("site/pressure.json").write_text(json.dumps(result, indent=2) + "\n")
