"""Compare test evidence across development builds before interpreting CPU or wall times."""
import argparse
import json
from pathlib import Path

from factors import check_cones
from history import audit, require
from profile_fanout import counters, read_rows, verdict


def validate_config(config, profile, users=96):
    p = config["pressure"]
    require(config["seed"] == 42 and config["language"] == "blood"
            and config["iterations"] == 1 and config["warmup"] == 0
            and p["experiment"] == "repair-loop" and not p.get("prime_check")
            and p["modules"] == p["test_groups"] == 96 and p["enum_users"] == users
            and p["functions"] == 4 and p["retries"] == (1 if profile else 3)
            and p.get("query_profile", False) is profile, "wrong workload or instrumentation")


def savings(block, target="restage"):
    """Positive numbers favor the target. Keep setup and diagnostic commands out."""
    arms = {s["arm"]: s for s in block}
    expected = ["control", "candidate", "restage"]
    if target == "reuse":
        expected.append(target)
    require(len(block) == len(expected) and set(arms) == set(expected), "incomplete round")
    result = {}
    for arm in expected[:-1]:
        result[arm] = {
            phase: {metric: (arms[arm][phase][metric] - arms[target][phase][metric]) / count
                    for metric in ("cpu_ns", "elapsed_ns")}
            for phase, count in (("first", 1), ("retries", 3), ("total", 1))
        }
    return result


def analyze(folder, reuse_users=None):
    order = [line.split() for line in (folder / "order.txt").read_text().splitlines()]
    arms = ["control", "candidate", "restage"]
    if reuse_users is not None:
        require(reuse_users in (1, 96), "wrong fanout")
        arms.append("reuse")
    users = reuse_users or 96
    n = len(arms)
    require([a for a, _ in order] == arms + arms[::-1] + arms, "schedule")
    require(len(set(run for _, run in order)) == 3 * n, "duplicate bundle")
    references, sessions, profiles = {}, [], []
    for index, (arm, run) in enumerate(order):
        rows = read_rows(run)
        profile = index >= 2 * n
        config = json.loads((Path("results") / run / "metadata.json").read_text())["config"]
        validate_config(config, profile, users)
        require(len(rows) == (3 if profile else 5), "incomplete session")
        require(all(not r["warmup"] and r["metrics"] == rows[0]["metrics"] and r["run"] == run
                    and r["validated"] and r["status"] == "passed"
                    for r in rows), "invalid measurements")
        if not profile:
            evidence, summary = audit(rows, False, 3, 96, 96)
            check_cones(rows[0]["metrics"], evidence, users)
            if not sessions:
                reference = evidence
            require(reference == evidence, "test or source disagreement")
            require(summary["cached"] == [0, 96 - users, 96, 96, 96], "unexpected reuse")
            observations = list(map(verdict, rows))
            require(references.setdefault(arm, observations) == observations, "build or reuse drift")
            sessions.append(dict(run=run, arm=arm, **summary))
        else:
            require(list(map(verdict, rows)) == references[arm][:3], "profile disagreement")
            profiles.append(dict(run=run, arm=arm, first=counters(rows[1]), retry=counters(rows[2])))
    require(len({s["compiler"] for s in sessions}) == n, "expected distinct builds")
    result = dict(schema=1, sessions=sessions, profiles=profiles)
    if reuse_users is not None:
        result.update(schema=2, enum_users=users)
    result[f"{arms[-1]}_savings_per_command_and_total"] = [
        savings(sessions[:n], arms[-1]), savings(sessions[n:], arms[-1])]
    return result


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("folder", type=Path)
    parser.add_argument("--reuse-users", type=int, choices=(1, 96))
    args = parser.parse_args()
    print(json.dumps(analyze(args.folder, args.reuse_users), indent=2))
