"""Audit complete replication evidence, then produce shareable numerical tables."""
import argparse
import csv
import hashlib
import json
from pathlib import Path
import statistics
import subprocess
import tempfile

from compare import require
from factors import check_cones
from history import audit, prefixes
from prepub import ARMS, HERE, SOURCE, schedule, sha
from profile_fanout import counters, read_rows, verdict
from restage import validate_config


def soft_revisions():
    with tempfile.TemporaryDirectory() as tmp:
        path = Path(tmp) / "main.blood"
        path.write_bytes((SOURCE / path.name).read_bytes())
        subprocess.run(["git", "apply", str(HERE/"soft-serve.patch")], cwd=tmp, check=True)
        changed = path.read_bytes().replace(b"Fail, Complete, Timeout,", b"Fail, Timeout, Complete,")
        return sha(path), hashlib.sha256(changed).hexdigest()


def validate_rows(rows, case, profile, revisions):
    require(len(rows) == (3 if profile else 5), "incomplete session")
    soft = case == "soft"
    users = 0 if soft else int(case)
    if not soft and not profile:
        evidence, _ = audit(rows, False, 3, 96, 96)
        check_cones(rows[0]["metrics"], evidence, users)
    signature, heads, compiler = [], [], set()
    for i, row in enumerate(rows):
        require(row["step"] == i and row["exit"] == int(i > 0)
                and row["argv"] == ["blood", "--json", "test"], "unexpected invocation")
        require(row["elapsed_ns"] > 0 and row["user_ns"] + row["system_ns"] > 0,
                "missing resource evidence")
        require(("admit verb=" in row["stderr"]) == profile, "profile drift")
        v = json.loads(row["stdout"])
        compiler.add(v["compiler_hash"])
        n = 1 if soft else 97
        cached = 0 if soft or i == 0 else (96-users if i == 1 else 96)
        require(v["ok"] == (i == 0) and v["failed"] == int(i > 0)
                and v["passed"] == n - int(i > 0) and v["cached"] == cached
                and v["executed"] == n - cached and len(v["choices"]) == n, "wrong counters")
        if soft:
            require(row["revision"] == revisions[int(i > 0)], "scheduler revision mismatch")
            choice = v["choices"][0]
            obs = choice["observation"]
            require(choice["name"] == "soft.simultaneous deadline" and not choice["cached"]
                    and obs["stop"] == ("Failed" if i else "Complete")
                    and (not i or ('"failed" != "delivered"' in obs["detail"]
                                   and "assert failed" in obs["detail"])), "wrong deadline verdict")
            row["tests"] = dict(cached=v["cached"])
        revision, code, _, executed, hits, choices = verdict(row)
        signature.append((revision, code, executed, hits, choices))
        heads.append((v["generation"], v["head"], v["evaluated"]))
    require(len(compiler) == 1 and heads[0][1] == heads[0][2] and heads[0][2] != heads[1][2],
            "invalid initial state")
    require(heads[1][1] in (heads[0][1], heads[1][2]), "invalid post-edit head")
    # Failure and retry can execute different subsets of the identical test suite.
    outcomes = [(s[0], [c[:3] for c in s[4]]) for s in signature]
    require(all(h == heads[1] for h in heads[2:]) and all(o == outcomes[1] for o in outcomes[2:])
            and all(s == signature[2] for s in signature[3:]),
            "unchanged retry drift")
    require(signature[0][0] != signature[1][0], "missing edit")
    if soft:
        require(signature[0][4][0][1] != signature[1][4][0][1], "deadline cone unchanged")
    return signature, compiler.pop(), heads[0][1] != heads[1][1]


def session(entry, rows, advanced):
    totals = prefixes(rows[1:])
    data = dict(index=entry["index"], block=entry["block"], case=entry["case"],
                arm=entry["arm"], load1=entry["load"][0], advanced=advanced)
    for key in ("cpu_ns", "elapsed_ns"):
        data["first_"+key] = totals[0][key]
        for i in range(1, 4):
            data[f"retry{i}_"+key] = totals[i][key] - totals[i-1][key]
        data["total_"+key] = totals[-1][key]
    return data


def contrasts(sessions):
    output = []
    for case in ("96", "1", "soft"):
        for block in range(1, 6):
            arms = ("control", "reuse") if case == "soft" else ARMS
            cells = {a: [s for s in sessions if (s["block"], s["case"], s["arm"]) ==
                        (block, case, a)] for a in arms}
            require(all(len(c) == 2 for c in cells.values()), "incomplete mirrored block")
            for other in arms[:-1]:
                item = dict(case=case, block=block, comparison=other)
                for key in ("cpu_ns", "elapsed_ns"):
                    def saving(phase):
                        field = phase + "_" + key
                        return (sum(s[field] for s in cells[other]) -
                                sum(s[field] for s in cells["reuse"])) / 2e6
                    unit = key.replace("_ns", "_ms")
                    item["first_"+unit] = saving("first")
                    item["through_retry1_"+unit] = saving("first")+saving("retry1")
                    item["mean_retry_"+unit] = (saving("total")-saving("first")) / 3
                    item["total_"+unit] = saving("total")
                    baseline = statistics.mean(s["total_"+key] for s in cells[other]) / 1e6
                    item["total_"+key.removesuffix("_ns")+"_pct"] = 100 * saving("total") / baseline
                output.append(item)
    return output


def analyze(folder):
    meta = json.loads((folder/"manifest.json").read_text())
    require(len(set(meta["compilers"].values())) == 4, "expected four distinct binaries")
    for name, digest in meta["inputs"].items():
        require(sha(Path(name)) == digest, f"input drift: {name}")
    order = [json.loads(line) for line in (folder/"order.jsonl").read_text().splitlines()]
    require([(r["block"], r["case"], r["arm"]) for r in order] == list(schedule()), "schedule")
    revisions = soft_revisions()
    refs, builds, heads, runs = {}, {}, {}, set()
    sessions, profiles = [], []
    for i, e in enumerate(order):
        case, arm, profile = e["case"], e["arm"], not e["block"]
        require(e["index"] == i and "error" not in e, "invalid session")
        if case == "soft":
            path = folder/f"{i:03}-{case}-{arm}.jsonl"
            rows = [json.loads(line) for line in path.read_text().splitlines()]
        else:
            run = e["run"]
            require(run not in runs, "duplicate bundle")
            runs.add(run)
            rows = read_rows(run)
            base = Path("results") / run
            env = json.loads((base/"environment.json").read_text())
            require(env["dirty"] is False and env["revision"] == meta["revision"], "checkout drift")
            validate_config(json.loads((base/"metadata.json").read_text())["config"], profile, int(case))
            require(all(r["run"] == run and r["validated"] and not r["warmup"]
                        and r["status"] == "passed" for r in rows), "invalid bundle")
        sig, compiler, advanced = validate_rows(rows, case, profile, revisions)
        require(builds.setdefault(arm, compiler) == compiler, "compiler drift")
        require(heads.setdefault((case, arm), advanced) == advanced, "head drift")
        require(refs.setdefault(case, sig)[:len(sig)] == sig, "source, cone or verdict drift")
        if profile:
            for label, row in zip(("first", "retry"), rows[1:], strict=True):
                profiles.append(dict(case=case, arm=arm, phase=label, **counters(row)))
        else:
            sessions.append(session(e, rows, advanced))
    require(len(set(builds.values())) == 4, "compiler identity collision")
    return sessions, profiles, contrasts(sessions)


def render(folder, destination):
    sessions, profiles, pairs = analyze(folder)
    destination.mkdir(exist_ok=True)
    for name, rows in (("sessions", sessions), ("profiles", profiles), ("contrasts", pairs)):
        with (destination/f"{name}.csv").open("w", newline="") as stream:
            writer = csv.DictWriter(stream, fieldnames=rows[0])
            writer.writeheader()
            writer.writerows(rows)
    summary = {}
    for case, arm in sorted({(r["case"], r["comparison"]) for r in pairs}):
        cell = [r for r in pairs if (r["case"], r["comparison"]) == (case, arm)]
        stats = {}
        for k in cell[0]:
            if k.endswith(("_ms", "_pct")):
                values = [r[k] for r in cell]
                stats[k] = dict(blocks=values, median=statistics.median(values),
                                minimum=min(values), maximum=max(values))
        summary[f"{case}-{arm}"] = stats
    (destination/"summary.json").write_text(json.dumps(summary, indent=2)+"\n")
    return sessions, profiles, pairs, summary


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("folder", type=Path)
    parser.add_argument("destination", type=Path)
    args = parser.parse_args()
    render(args.folder, args.destination)
