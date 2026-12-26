"""Audit diagnostic invocations against timed test evidence, never pool their times."""
import json
import re
import sys
from pathlib import Path

from factors import analyze, require


def read_rows(run):
    require(re.fullmatch(r"[0-9]+-[0-9]+", run), "invalid ID")
    path = Path("results") / run / "measurements.jsonl"
    return [json.loads(line) for line in path.read_text().splitlines()]


def verdict(row):
    v = json.loads(row["stdout"])
    return (row["revision"], row["exit"], v["compiler_hash"], v["executed"], v["cached"],
            sorted((c["name"], c["cone"], c["observation"]["stop"], c["cached"]) for c in v["choices"]))


def counters(row):
    log = row["stderr"]
    routes = re.findall(r"^admit verb=test path=(\w+) edits=(\d+)", log, re.M)
    queries = re.findall(r"^query files=.*$", log, re.M)
    require(len(queries) == len(routes) == 1, "missing or ambiguous profile")
    fields = dict(re.findall(r"(\w+)=(\d+)", queries[0]))
    return dict(path=routes[0][0], edits=int(routes[0][1]), cached=row["tests"]["cached"],
                **{k: int(fields[k]) for k in ("checks", "producers", "pages")})


def profile(folder, timed):
    measurements = analyze(timed, fanout=True)
    references = {(s["metrics"]["enum_users"], s["arm"]): s["run"] for s in measurements["sessions"]}
    result = []
    for line in (folder / "order.txt").read_text().splitlines():
        count, arm, run = line.split()
        n = int(count)
        ref = read_rows(references.pop((n, arm)))
        rows = read_rows(run)
        require(len(rows) == 3 and all(r["validated"] and r["status"] == "passed" and r["run"] == run
                                      for r in rows), "incomplete profile")
        require(list(map(verdict, rows)) == list(map(verdict, ref[:3])), "profile changed evidence")
        result.append(dict(run=run, users=n, arm=arm, first=counters(rows[1]), retry=counters(rows[2])))
    require(not references, "missing profile sessions")
    return dict(schema=1, sessions=result)


if __name__ == "__main__":
    print(json.dumps(profile(Path(sys.argv[1]), Path(sys.argv[2])), indent=2))
