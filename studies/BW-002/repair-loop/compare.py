"""Compare one instrumented four-workflow block from each compiler."""

import json
import re
import sys
from pathlib import Path


def require(ok, message):
    if not ok:
        raise ValueError(message)


def load(folder, arm):
    run = json.loads((folder / f"{arm}.json").read_text())["id"]
    require(re.fullmatch(r"[0-9]+-[0-9]+", run), "unexpected run id")
    root = Path("results") / run
    config = json.loads((root / "metadata.json").read_text())["config"]
    require(config["pressure"]["query_profile"], "expected instrumented run")
    rows = [json.loads(line) for line in (root / "measurements.jsonl").read_text().splitlines()]
    require(len(rows) == 17, f"incomplete block {run}")
    result = []
    for row in rows:
        require(row["validated"] and row["status"] == "passed" and not row["warmup"], row["name"])
        record = {k: row[k] for k in ("kind", "step", "operation", "edit", "revision", "exit")}
        verdict = json.loads(row["stdout"])
        record.update(head=verdict["head"], evaluated=verdict["evaluated"])
        if row["operation"] == "test":
            record["tests"] = row["tests"]
        else:
            record["answers"] = verdict["answers"]
        paths = re.findall(r"^admit verb=\w+ path=(\w+) edits=(\d+)$", row["stderr"], re.M)
        require(len(paths) <= 1, "ambiguous admission profile")
        record["profile"] = paths[0] if paths else None
        record["elapsed_ns"] = row["elapsed_ns"]
        result.append(record)
    direct = [r for r in result if r["kind"] == "repair-developer"]
    require(len(direct) == 4, "missing direct trials")
    for row in direct[1:]:
        require(row["head"] == direct[0]["head"] != row["evaluated"], "unexpected head advance")
        require(row["evaluated"] == direct[1]["evaluated"], "unstable revision")
        require(row["exit"] == 1 and row["tests"]["priority_cached"] is False, "failure suppressed")
    return {"id": run, "sha256": (folder / f"{arm}.sha256").read_text().split()[0], "rows": result}


def compare(folder):
    arms = {arm: load(folder, arm) for arm in ("control", "candidate")}
    require(arms["control"]["sha256"] != arms["candidate"]["sha256"], "identical compilers")
    for a, b in zip(arms["control"]["rows"], arms["candidate"]["rows"], strict=True):
        for key in a.keys() - {"profile", "elapsed_ns"}:
            require(a[key] == b.get(key), (a["kind"], a["step"], key))
    return arms


if __name__ == "__main__":
    print(json.dumps(compare(Path(sys.argv[1])), indent=2))
