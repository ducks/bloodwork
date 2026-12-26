"""Exercise rejection paths on copies of an actual completed campaign."""

import json
import sys
from copy import deepcopy
from pathlib import Path

from campaign import audit, campaign, require


def reject(rows, run, label):
    try:
        audit(rows, run, len(rows) >= 41)
    except ValueError:
        return
    raise AssertionError(label)


def validate_campaign(folder):
    result = campaign(folder)
    sessions = result["sessions"]
    run = sessions[0]["id"]
    rows = [json.loads(line) for line in (Path("results") / run / "measurements.jsonl").read_text().splitlines()]
    reject(rows[:-1], run, "incomplete session")
    for key, value in (("status", "timed_out"), ("revision", "other"), ("warmup", True),
                       ("stderr", "admit verb=test path=full edits=1")):
        copy = deepcopy(rows)
        copy[2][key] = value
        reject(copy, run, key)
    copy = deepcopy(rows)
    copy[2]["tests"]["priority_cached"] = True
    reject(copy, run, "cached assertion")
    copy = deepcopy(rows)
    v = json.loads(copy[2]["stdout"])
    v["head"] = v["evaluated"]
    copy[2]["stdout"] = json.dumps(v)
    reject(copy, run, "premature head advance")
    for name, data in result["paired"].items():
        for pair, (a, b, i) in zip(data["pairs"], [(0, 1, 0), (0, 1, 1), (3, 2, 0), (3, 2, 1)], strict=True):
            x = sum(sessions[a]["blocks"][i][name]["commands_ns"])
            y = sum(sessions[b]["blocks"][i][name]["commands_ns"])
            require(pair["saving_ns"] == x - y and pair["ratio"] == x / y, name)
    print("Rejected seven mutations and checked all 16 pairs")


if __name__ == "__main__":
    validate_campaign(Path(sys.argv[1]))
