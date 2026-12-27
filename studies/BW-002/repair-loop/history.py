"""Compare developer retries across histories without requiring identical head IDs."""

import json
import re
import sys
from pathlib import Path

from compare import require


def costs(rows):
    return dict(cpu_ns=sum(r["user_ns"] + r["system_ns"] for r in rows),
                elapsed_ns=sum(r["elapsed_ns"] for r in rows),
                peak_rss_bytes=max(r["peak_rss_bytes"] for r in rows))


def crossings(deltas):
    """Upstream minus patched cumulative cost. Ties break a sustained lead."""
    require(bool(deltas), "no observations")
    changes = []
    previous = 0
    for retry, delta in enumerate(deltas):
        sign = (delta > 0) - (delta < 0)
        if sign:
            if previous and sign != previous:
                changes.append(retry)
            previous = sign
    ahead = [i for i, d in enumerate(deltas) if d < 0]
    last_loss_or_tie = max((i for i, d in enumerate(deltas) if d >= 0), default=-1)
    return dict(started_behind=deltas[0] > 0,
                first_upstream_lead=ahead[0] if ahead else None,
                reversals=changes,
                upstream_ahead_through_end=last_loss_or_tie + 1 if deltas[-1] < 0 else None)


def prefixes(rows):
    cpu = elapsed = 0
    totals = []
    for row in rows:
        cpu += row["user_ns"] + row["system_ns"]
        elapsed += row["elapsed_ns"]
        totals.append(dict(cpu_ns=cpu, elapsed_ns=elapsed))
    return totals


def audit(rows, checked, retries=None, modules=4, groups=None):
    tests = (modules if groups is None else groups) + 1
    count = 17 + 4 * checked if retries is None else retries + 2 + checked
    require(len(rows) == count, "incomplete session")
    for row in rows:
        require(row["validated"] and row["status"] == "passed" and not row["warmup"]
                and "admit verb=" not in row["stderr"], "invalid or instrumented session")
    kind = "repair-developer" if retries is None else "repair-retries"
    developer = [r for r in rows if r["kind"] == kind]
    require(len(developer) == (4 + checked if retries is None else count), "missing test")
    if checked:
        seal = developer.pop(0)
        require(seal["operation"] == "check" and seal["exit"] == seal["step"] == 0
                and seal["revision"] == developer[0]["revision"]
                and json.loads(seal["stdout"])["head"] == json.loads(developer[0]["stdout"])["head"],
                "invalid checked baseline")
    evidence, heads, snapshots, compilers = [], [], [], set()
    for index, row in enumerate(developer):
        require(row["metrics"]["modules"] == modules and row["metrics"]["tests"] == tests,
                "model dimensions disagree")
        require(row["step"] == index and row["operation"] == "test"
                and row["edit"] == ("reverse" if index else "ordered")
                and row["exit"] == int(index > 0), "unexpected sequence")
        if index > 1:
            require(row["changes"] == {} and row["cache_mode"] == "unchanged", "unexpected edit")
        if groups is not None:
            require(row["metrics"]["test_groups"] == groups
                    and row["metrics"]["score_assertions"] == 96, "wrong grouping")
        result = json.loads(row["stdout"])
        require(row["elapsed_ns"] > 0 and row["peak_rss_bytes"] > 0, "missing resource sample")
        compilers.add(result["compiler_hash"])
        heads.append(result["head"])
        snapshots.append(result["evaluated"])
        choices = {c["name"]: c for c in result["choices"]}
        require(len(choices) == len(result["choices"]) == tests, "wrong suite")
        require(result["cached"] == row["tests"]["cached"] == sum(c["cached"] for c in choices.values())
                and result["executed"] == row["tests"]["executed"] == tests - result["cached"]
                and result["failed"] == row["tests"]["failed"] == int(index > 0)
                and result["ok"] == (index == 0),
                "bad counters")
        signature = {}
        for name, choice in choices.items():
            broken = index > 0 and name == "probe.m0.fixed priority"
            obs = choice["observation"]
            require(obs["stop"] == ("Failed" if broken else "Complete"), "wrong verdict")
            if broken:
                require(choice["cached"] is False and "assert failed" in obs["detail"], "invalid failure")
            signature[name] = (choice["cone"], obs["stop"])
        require("probe.m0.fixed priority" in choices, "missing assertion")
        evidence.append((row["revision"], signature))
    require(evidence[0][0] != evidence[1][0] and all(e == evidence[1] for e in evidence[2:]),
            "revision or test changed on retry")
    require(len(set(snapshots[1:])) == len(set(heads[1:])) == len(compilers) == 1,
            "unstable retry or compiler")
    require(heads[0] == snapshots[0] and snapshots[1] != snapshots[0]
            and heads[1] in (heads[0], snapshots[1]), "unexpected store history")
    summary = dict(compiler=compilers.pop(), advanced=heads[1] != heads[0],
                          cached=[r["tests"]["cached"] for r in developer],
                          first=costs(developer[1:2]), retries=costs(developer[2:]),
                          total=costs(developer[1:]))
    if retries is not None:
        summary["prefixes"] = prefixes(developer[1:])
    return evidence, summary


def analyze(folder):
    order = [line.split() for line in (folder / "order.txt").read_text().splitlines()]
    half = ["control-test", "candidate-test", "candidate-checked", "control-checked"]
    require([trial for trial, _ in order] == half + half[::-1], "wrong order")
    require(len({run for _, run in order}) == 8, "repeated bundle")
    sessions, binaries = [], {}
    for trial, run in order:
        require(re.fullmatch(r"[0-9]+-[0-9]+", run), "invalid run")
        arm, mode = trial.split("-")
        checked = mode == "checked"
        root = Path("results") / run
        config = json.loads((root / "metadata.json").read_text())["config"]
        pressure = config["pressure"]
        require(pressure.pop("prime_check", False) == checked and not pressure.get("query_profile")
                and pressure["experiment"] == "repair-loop" and pressure["modules"] in (4, 16, 48, 96)
                and pressure["functions"] == 4 and config["seed"] == 42, "wrong configuration")
        rows = [json.loads(s) for s in (root / "measurements.jsonl").read_text().splitlines()]
        require(all(r["run"] == run for r in rows), "mixed bundles")
        evidence, summary = audit(rows, checked, pressure.get("retries"), pressure["modules"])
        if not sessions:
            reference, settings = evidence, config
        require(reference == evidence and config == settings, "unmatched source, cones, verdict or settings")
        require(binaries.setdefault(arm, summary["compiler"]) == summary["compiler"], "compiler changed")
        sessions.append(dict(trial=trial, run=run, **summary))
    require(len(set(binaries.values())) == 2, "same compiler")
    pairs = []
    for a, b in [(0, 1), (7, 6), (3, 2), (4, 5)]:
        left, right = sessions[a], sessions[b]
        delta = {phase: {key: left[phase][key] - right[phase][key] for key in left[phase]}
                 for phase in ("first", "retries", "total")}
        pair = dict(control=a + 1, candidate=b + 1, control_minus_candidate=delta)
        if "prefixes" in left:
            pair["crossings"] = {
                key: crossings([x[key] - y[key] for x, y in
                                zip(left["prefixes"], right["prefixes"], strict=True)])
                for key in ("cpu_ns", "elapsed_ns")
            }
        pairs.append(pair)
    return dict(schema=1, sessions=sessions, pairs=pairs)


if __name__ == "__main__":
    print(json.dumps(analyze(Path(sys.argv[1])), indent=2))
