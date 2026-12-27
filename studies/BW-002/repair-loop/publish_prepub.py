"""Rebuild the public BW-002.5 extract from verified local bundles."""
import json
from pathlib import Path
import sys
from tempfile import TemporaryDirectory

from prepub_report import render


def extract(folder):
    with TemporaryDirectory() as tmp:
        sessions, profiles, contrasts, summary = render(folder, Path(tmp))
    order = [json.loads(line) for line in (folder / "order.jsonl").read_text().splitlines()]
    for session in sessions:
        session["run"] = order[session["index"]].get("run")
    for i, row in enumerate(r for r in order if not r["block"]):
        for entry in profiles[2*i:2*i+2]:
            entry.update(index=row["index"], run=row.get("run"))
    return dict(
        schema=1, study="BW-002.5", collection=folder.name,
        inputs=json.loads((folder / "manifest.json").read_text()),
        cases={"1": "One enum user", "96": "96 enum users", "soft": "Adapted Soft Serve"},
        builds={"control": "Blood 1e9b6be", "candidate": "Unit permutation",
                "restage": "Permutation with staged publication",
                "reuse": "Staged publication with exact-coverage ancestor reuse"},
        method=[
            "Five blocks with two mirrored sessions per build and workload in each block.",
            "Session costs in ns exclude passing setup. Totals include the first failure and three retries.",
            "Block differences in ms use comparator mean minus reuse mean. Percentages use comparator mean as denominator.",
            "Profiles use separate sessions with one retry. No profile time enters timing totals.",
            "Index identifies collection order. Soft Serve uses direct subprocess records with null run ID.",
            "load1 is one-minute Linux load before the session. advanced means the first failure changed the staged head."
        ],
        sessions=sessions, profiles=profiles, contrasts=contrasts, summary=summary)


if __name__ == "__main__":
    print(json.dumps(extract(Path(sys.argv[1])), indent=2, allow_nan=False))
