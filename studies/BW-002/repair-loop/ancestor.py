"""Compare instrumented query decisions without interpreting profile durations."""
import json
import re
import sys
from pathlib import Path

from factors import check_cones
from history import require
from profile_fanout import counters, read_rows, verdict


def trace(row, mode):
    log = row["stderr"]
    parents = re.findall(r"^bw-parent (.*)$", log, re.M)
    replay = re.findall(r"^replay .*proof_reads=(\d+) proof_hits=(\d+)", log, re.M)
    require(len(parents) == len(replay) == 1, "missing or ambiguous parent/replay")
    fields = dict(pair.split("=") for pair in parents[0].split())
    require(fields.pop("mode") == mode, "wrong probe mode")
    require(set(fields) == {"gen", "opened", "at_owner", "workspace", "attached",
                            "ancestor", "borrowed"}, "incomplete parent trace")
    parent = {k: json.loads(v) for k, v in fields.items()}
    reads, hits = map(int, replay[0])
    return dict(**counters(row), parent=parent, proof_reads=reads, proof_hits=hits)


def analyze(folder):
    order = [line.split() for line in (folder / "order.txt").read_text().splitlines()]
    require([(int(n), m) for n, m, _ in order] ==
            [(96, "off"), (96, "on"), (1, "on"), (1, "off")], "schedule")
    require(len({run for _, _, run in order}) == 4, "duplicate run")
    sessions, references, builds = [], {}, set()
    for n, mode, run in order:
        users = int(n)
        rows = read_rows(run)
        config = json.loads((Path("results") / run / "metadata.json").read_text())["config"]
        p = config["pressure"]
        require(config["seed"] == 42 and config["warmup"] == 0 and config["iterations"] == 1
                and p["experiment"] == "repair-loop" and p["modules"] == p["test_groups"] == 96
                and p["enum_users"] == users and p["functions"] == 4 and p["retries"] == 1
                and p["query_profile"] and not p.get("prime_check"), "wrong workload")
        require(len(rows) == 3 and all(r["validated"] and r["status"] == "passed"
                and r["run"] == run and not r["warmup"] and r["step"] == i
                and r["exit"] == int(i > 0) and r["operation"] == "test"
                for i, r in enumerate(rows)), "invalid session")
        results = [json.loads(r["stdout"]) for r in rows]
        evidence = []
        for i, (row, result) in enumerate(zip(rows, results)):
            builds.add(result["compiler_hash"])
            choices = {c["name"]: (c["cone"], c["observation"]["stop"]) for c in result["choices"]}
            require(len(choices) == len(result["choices"]) == 97, "wrong suite")
            require(all(stop == ("Failed" if i and name == "probe.m0.fixed priority" else "Complete")
                        for name, (_, stop) in choices.items()), "wrong failure")
            evidence.append((row["revision"], choices))
        check_cones(rows[0]["metrics"], evidence, users)
        require(evidence[1] == evidence[2] and not rows[2]["changes"], "retry drift")
        require([r["cached"] for r in results] == [0, 96-users, 96], "unexpected reuse")
        history = [(r["generation"], r["head"], r["evaluated"]) for r in results]
        require([g for g, _, _ in history] == [1, 2, 2] and history[1] == history[2]
                and all(h == e for _, h, e in history), "unexpected staged history")
        signature = (history, list(map(verdict, rows)))
        require(references.setdefault(users, signature) == signature, "paired disagreement")
        sessions.append(dict(users=users, mode=mode, run=run,
                             edit=trace(rows[1], mode), retry=trace(rows[2], mode)))
    require(len(builds) == 1, "compiler changed")
    return dict(schema=1, compiler=builds.pop(), sessions=sessions)


if __name__ == "__main__":
    print(json.dumps(analyze(Path(sys.argv[1])), indent=2))
