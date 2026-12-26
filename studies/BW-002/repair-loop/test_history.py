"""Exercise the history audit on copies of one measured developer sequence."""
import json
import sys
from copy import deepcopy
from pathlib import Path

from history import audit, require


def reject(rows):
    try:
        audit(rows, False)
    except ValueError:
        return
    raise AssertionError("accepted mismatched evidence")


def test_session(path):
    rows = [json.loads(line) for line in path.read_text().splitlines()]
    _, summary = audit(rows, False)
    retries = rows[2:4]
    require(summary["retries"]["cpu_ns"] == sum(r["user_ns"] + r["system_ns"] for r in retries)
            and summary["total"]["elapsed_ns"] == sum(r["elapsed_ns"] for r in rows[1:4])
            and summary["total"]["peak_rss_bytes"] == max(r["peak_rss_bytes"] for r in rows[1:4]),
            "priming included or costs wrong")
    reject(rows[:-1])
    for key, value in (("revision", "wrong"), ("elapsed_ns", 0), ("exit", 0), ("validated", False)):
        changed = deepcopy(rows)
        changed[2][key] = value
        reject(changed)
    for key, value in (("head", "unknown"), ("evaluated", "changed"), ("cached", 5)):
        changed = deepcopy(rows)
        result = json.loads(changed[2]["stdout"])
        result[key] = value
        changed[2]["stdout"] = json.dumps(result)
        reject(changed)
    for key, value in (("cone", "changed"), ("cached", True)):
        changed = deepcopy(rows)
        result = json.loads(changed[2]["stdout"])
        priority = next(c for c in result["choices"] if c["name"] == "probe.m0.fixed priority")
        priority[key] = value
        changed[2]["stdout"] = json.dumps(result)
        reject(changed)
    print("Checked resource arithmetic and rejected ten mutations")


if __name__ == "__main__":
    test_session(Path(sys.argv[1]))
