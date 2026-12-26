"""Audit and summarize ordered 4, 16, 48, 96 module retry campaigns."""
import json
import sys
from pathlib import Path

from history import analyze, require

SIZES = (4, 16, 48, 96)


def collect(folders):
    campaigns = []
    versions = {}
    for modules, folder in zip(SIZES, folders, strict=True):
        data = analyze(folder)
        hashes = {arm: (folder / (arm + ".sha256")).read_text().split()[0]
                  for arm in ("control", "candidate", "harness")}
        require(len(set(hashes.values())) == 3, "identical binaries")
        if not campaigns:
            baseline = hashes
        require(baseline == hashes, "binary mismatch across sizes")
        for i, session in enumerate(data["sessions"]):
            arm, setup = session["trial"].split("-")
            require(versions.setdefault(arm, session["compiler"]) == session["compiler"],
                    "compiler identity changed")
            root = Path("results") / session["run"]
            config = json.loads((root / "metadata.json").read_text())["config"]
            p = config["pressure"]
            require(p.pop("modules") == modules and p["retries"] == 50
                    and p.pop("prime_check", False) == (setup == "checked"), "wrong trial")
            if not campaigns and not i:
                reference = config
            require(config == reference, "configuration changed across campaigns")
            rows = [json.loads(s) for s in (root / "measurements.jsonl").read_text().splitlines()]
            if not i:
                dimensions = rows[0]["metrics"]
            require(dimensions["edges"] == modules - 1 and dimensions["depth"] == 1
                    and all(row["metrics"] == dimensions for row in rows), "workload drift")
            require(len(session["prefixes"]) == 51, "missing prefix")
            for prefix, row in zip(session["prefixes"], rows[-51:], strict=True):
                require(prefix["elapsed_ns"] == row["cumulative_feedback_ns"], "elapsed mismatch")
        campaigns.append(dict(metrics=dimensions, **data))
    return dict(schema=1, binary_sha256=baseline, common_config=reference, campaigns=campaigns)


if __name__ == "__main__":
    print(json.dumps(collect(list(map(Path, sys.argv[1:]))), indent=2))
