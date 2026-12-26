"""Paired test-first retry costs for a two-by-two workload design."""
import json
import re
import sys
from pathlib import Path

from history import audit, crossings, require


def effects(cost):
    """Simple effects at each level of the other factor, in CPU ns per retry."""
    modules = [cost[96, t] - cost[4, t] for t in (4, 96)]
    groups = [cost[m, 96] - cost[m, 4] for m in (4, 96)]
    return dict(module_effect_ns=modules, group_effect_ns=groups,
                interaction_ns=modules[1] - modules[0])


def compare_pair(a, b):
    result = {}
    for metric in ("cpu_ns", "elapsed_ns"):
        deltas = [x[metric] - y[metric] for x, y in zip(a["prefixes"], b["prefixes"], strict=True)]
        result[metric] = dict(crossings=crossings(deltas), first_saving=deltas[0],
                              extra_per_retry=(deltas[0] - deltas[-1]) / 50,
                              final_saving=deltas[-1])
    return result


def analyze(folder):
    order = [line.split() for line in (folder / "order.txt").read_text().splitlines()]
    first = [(m, t, arm) for m, t in [(4, 4), (96, 96), (4, 96), (96, 4)]
             for arm in (("control", "candidate") if m == 4 else ("candidate", "control"))]
    require([(int(m), int(t), arm) for m, t, arm, _ in order] == first + first[::-1], "schedule")
    require(len({r for _, _, _, r in order}) == 16, "duplicate session")
    sessions, proofs, compilers, production = [], {}, {}, {}
    for m, t, arm, run in order:
        require(re.fullmatch(r"[0-9]+-[0-9]+", run), "invalid bundle ID")
        modules, groups = int(m), int(t)
        root = Path("results") / run
        config = json.loads((root / "metadata.json").read_text())["config"]
        p = config["pressure"]
        require(p.pop("modules") == modules and p.pop("test_groups") == groups
                and p["functions"] == 4 and p["retries"] == 50
                and p["experiment"] == "repair-loop" and not p.get("prime_check")
                and not p.get("query_profile") and config["seed"] == 42, "wrong workload")
        if not sessions:
            baseline = config
        require(config == baseline, "configuration drift")
        rows = [json.loads(s) for s in (root / "measurements.jsonl").read_text().splitlines()]
        require(all(r["run"] == run and r["metrics"] == rows[0]["metrics"] for r in rows),
                "mixed bundle")
        require(set(rows[1]["changes"]) == {"m0.blood"}, "unexpected production edit")
        sources = {name: change for name, change in rows[0]["changes"].items()
                   if name != "main.blood"}
        fingerprints = (sources, rows[1]["changes"])
        require(len(sources) == modules + 1 and
                production.setdefault(modules, fingerprints) == fingerprints,
                "production module changed with grouping")
        evidence, summary = audit(rows, False, 50, modules, groups)
        require(proofs.setdefault((modules, groups), evidence) == evidence, "mismatched evidence")
        require(compilers.setdefault(arm, summary["compiler"]) == summary["compiler"], "binary drift")
        require(all(total["elapsed_ns"] == row["cumulative_feedback_ns"]
                    for total, row in zip(summary["prefixes"], rows[1:], strict=True)), "wrong totals")
        sessions.append(dict(run=run, arm=arm, metrics=rows[0]["metrics"], **summary))
    require(len(set(compilers.values())) == 2, "identical compilers")
    rounds = []
    for start in (0, 8):
        pairs, cost = [], {}
        for i in range(start, start + 8, 2):
            a, b = sessions[i:i + 2]
            if a["arm"] == "candidate":
                a, b = b, a
            m, t = a["metrics"]["modules"], a["metrics"]["test_groups"]
            result = compare_pair(a, b)
            cost[m, t] = result["cpu_ns"]["extra_per_retry"]
            pairs.append(dict(modules=m, groups=t, control=a["run"], candidate=b["run"], **result))
        rounds.append(dict(pairs=pairs, **effects(cost)))
    hashes = {key: (folder / (key + ".sha256")).read_text().split()[0]
              for key in ("harness", "control", "candidate")}
    require(all(re.fullmatch("[a-f0-9]{64}", h) for h in hashes.values())
            and len(set(hashes.values())) == 3, "invalid binary hashes")
    return dict(schema=1, binary_sha256=hashes, common_config=baseline,
                sessions=sessions, rounds=rounds)


if __name__ == "__main__":
    print(json.dumps(analyze(Path(sys.argv[1])), indent=2))
