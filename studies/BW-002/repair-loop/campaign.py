"""Audit verified BW-002 bundles and compute paired, post-priming costs."""

import json
import re
import sys
from pathlib import Path
from statistics import median

from compare import require

EDITS = {
    "developer": ["reverse"] * 3,
    "defensive": ["reverse"] * 4,
    "agent": ["reverse", "wrong-fix", "fixed"],
    "control": ["fixed"] * 3,
}


def audit(rows, run, prime_check=False):
    """Keep test and store evidence independent of measured resource use."""
    require(len(rows) == (42 if prime_check else 34), f"expected two complete blocks in {run}")
    evidence, blocks, compilers = [], [], set()
    for block in range(2):
        costs = {}
        for name, edits in EDITS.items():
            group = [r for r in rows if r["kind"] == f"repair-{name}" and r["iteration"] == block]
            if prime_check:
                require(len(group) == 2 + len(edits), (run, block, name))
                seal = group.pop(0)
                require(seal["run"] == run and seal["validated"] and seal["status"] == "passed"
                        and seal["step"] == 0 and seal["operation"] == "check" and not seal["warmup"]
                        and seal["revision"] == group[0]["revision"] and seal["exit"] == 0
                        and seal["cache"] == group[0]["cache"] and "admit verb=" not in seal["stderr"],
                        (run, block, name, "bad seal"))
                check = json.loads(seal["stdout"])
                require(check["ok"] and check["head"] == json.loads(group[0]["stdout"])["head"],
                        "unexpected checked baseline")
                evidence.append([seal["revision"], check["head"], check["answers"]])
            require(len(group) == 1 + len(edits), (run, block, name))
            for index, (row, edit) in enumerate(zip(group, ["ordered", *edits], strict=True)):
                where = (run, block, name, index)
                op = "check" if name == "defensive" and index == 1 else "test"
                require(row["validated"] and row["status"] == "passed" and not row["warmup"], where)
                require(row["run"] == run and row["step"] == index and row["edit"] == edit, where)
                require(row["operation"] == op and row["language"] == "blood", where)
                require(row["metrics"]["modules"] == 96 and row["metrics"]["tests"] == 97, where)
                require(row["elapsed_ns"] > 0 and row["peak_rss_bytes"] > 0, where)
                require("admit verb=" not in row["stderr"], (where, "profiling active"))
                v = json.loads(row["stdout"])
                record = [row[k] for k in ("kind", "step", "operation", "edit", "revision",
                                           "before", "changes", "exit", "workload", "metrics")]
                record.extend([v["head"], v["evaluated"]])
                if op == "test":
                    compilers.add(v["compiler_hash"])
                    tests = row["tests"]
                    broken = edit in {"reverse", "wrong-fix"}
                    require(row["exit"] == int(broken) and v["ok"] == (not broken), where)
                    require(tests["failed"] == int(broken) and tests["passed"] == 97 - int(broken), where)
                    require(tests["executed"] + tests["cached"] == 97, where)
                    if broken:
                        require(tests["priority_cached"] is False, (where, "cached failure"))
                    if name == "developer":
                        if index == 0:
                            base = v["head"]
                        else:
                            require(base == v["head"] != v["evaluated"], (where, "head advanced"))
                            if index == 1:
                                pending = v["evaluated"]
                            require(pending == v["evaluated"], (where, "unstable revision"))
                    record.append(tests)
                else:
                    require(row["exit"] == 0 and v["ok"] and not v["diagnostics"], where)
                    record.append(v["answers"])
                evidence.append(record)
            measured = group[1:]
            costs[name] = {
                "prime_ns": group[0]["elapsed_ns"],
                "commands_ns": [r["elapsed_ns"] for r in measured],
                "total_ns": sum(r["elapsed_ns"] for r in measured),
                "cpu_ns": sum(r["user_ns"] + r["system_ns"] for r in measured),
                "peak_rss_bytes": max(r["peak_rss_bytes"] for r in measured),
                "cache_delta_bytes": group[-1]["storage"]["allocated_bytes"]
                                     - group[0]["storage"]["allocated_bytes"],
            }
        blocks.append(costs)
    require(len(compilers) == 1, (run, "compiler changed"))
    width = 21 if prime_check else 17
    require(evidence[:width] == evidence[width:], (run, "block mismatch"))
    return evidence, {"id": run, "compiler_hash": compilers.pop(), "blocks": blocks}


def summarize(sessions):
    results = {}
    for workflow in EDITS:
        pairs = []
        for a, b in [(0, 1), (3, 2)]:
            for index in range(2):
                control = sessions[a]["blocks"][index][workflow]
                candidate = sessions[b]["blocks"][index][workflow]
                pairs.append({
                    "sessions": [a + 1, b + 1], "block": index + 1,
                    "cpu_saving_ns": control["cpu_ns"] - candidate["cpu_ns"],
                    "saving_ns": control["total_ns"] - candidate["total_ns"],
                    "ratio": control["total_ns"] / candidate["total_ns"],
                    "rss_saving_bytes": control["peak_rss_bytes"] - candidate["peak_rss_bytes"],
                })
        results[workflow] = {
            "pairs": pairs,
            "median_saving_ns": median(p["saving_ns"] for p in pairs),
            "median_ratio": median(p["ratio"] for p in pairs),
            "median_rss_saving_bytes": median(p["rss_saving_bytes"] for p in pairs),
        }
        for arm in ("control", "candidate"):
            trials = [block[workflow] for s in sessions if s["arm"] == arm for block in s["blocks"]]
            results[workflow][arm] = {
                key: median(t[key] for t in trials)
                for key in ("prime_ns", "total_ns", "cpu_ns", "peak_rss_bytes", "cache_delta_bytes")
            }
    return results


def campaign(folder):
    order = [line.split() for line in (folder / "order.txt").read_text().splitlines()]
    require([a for a, _, _ in order] == ["control", "candidate", "candidate", "control"], "order")
    require(len({r for _, _, r in order}) == 4, "repeated run")
    sessions = []
    for arm, digest, run in order:
        require(re.fullmatch(r"[0-9]+-[0-9]+", run) and re.fullmatch("[a-f0-9]{64}", digest), run)
        root = Path("results") / run
        config = json.loads((root / "metadata.json").read_text())["config"]
        require(config["iterations"] == 2 and config["warmup"] == 0 and config["seed"] == 42, run)
        require(not config["pressure"].get("query_profile"), "instrumented")
        require(config["pressure"]["experiment"] == "repair-loop", run)
        rows = [json.loads(line) for line in (root / "measurements.jsonl").read_text().splitlines()]
        evidence, summary = audit(rows, run, config["pressure"].get("prime_check", False))
        if sessions:
            require(evidence == reference and config == original, (run, "mismatched evidence or config"))
        else:
            reference, original = evidence, config
        sessions.append(dict(summary, arm=arm, binary_sha256=digest))
    for key in ("binary_sha256", "compiler_hash"):
        a, b, c, d = (s[key] for s in sessions)
        require(a == d and b == c and a != b, key)
    output = {"schema": 1, "sessions": sessions, "paired": summarize(sessions)}
    if original["pressure"].get("prime_check"):
        output["prime_check"] = True
    return output


if __name__ == "__main__":
    print(json.dumps(campaign(Path(sys.argv[1])), indent=2))
