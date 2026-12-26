"""Rebuild the public BW-002 extracts after verifying the eight local bundles.

Run from the repository root with the enum and repair campaign directories,
in that order. Only numeric observations, trial labels and hashes leave results/.
"""
import json
import sys
from pathlib import Path


def extract(folder, name, count):
    summary = json.loads((folder / "paired.json").read_text())
    sessions = summary["sessions"]
    if [s["arm"] for s in sessions] != ["control", "candidate", "candidate", "control"]:
        raise ValueError("unexpected session order")
    for session in sessions:
        path = Path("results") / session["id"] / "measurements.jsonl"
        observations = []
        for line in path.read_text().splitlines():
            row = json.loads(line)
            if row["run"] != session["id"] or not row["validated"] or row["status"] != "passed":
                raise ValueError(path)
            item = {k: row[k] for k in (
                "kind", "iteration", "step", "edit", "operation", "revision", "exit",
                "elapsed_ns", "user_ns", "system_ns", "peak_rss_bytes", "validated")}
            if row["operation"] == "test":
                item["tests"] = {k: row["tests"][k] for k in ("executed", "cached", "failed")}
            if row["operation"] == "execute":
                item["output"] = int(row["stdout"])
            observations.append(item)
        if len(observations) != count:
            raise ValueError(path)
        session["observations"] = observations
    summary.update(study="BW-002", schema=1, campaign=name, compiler_mode="dev")
    (Path("site") / (name + ".json")).write_text(json.dumps(summary, indent=2) + "\n")


if __name__ == "__main__":
    enum, repair = map(Path, sys.argv[1:])
    extract(enum, "enum-docs", 22)
    extract(repair, "repair-loop", 34)
