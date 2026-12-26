"""Audit and summarize an E26 ABBA run after bloodwork results verify."""
import json
from pathlib import Path
from statistics import median
import sys


def session(run):
    bundle = Path("results") / run
    rows = [json.loads(line) for line in (bundle / "measurements.jsonl").read_text().splitlines()]
    assert len(rows) == 22
    assert all(r["validated"] and r["status"] == "passed" and not r["warmup"]
               and r["kind"] == "enum-docs" and r["run"] == run for r in rows)
    assert [r["operation"] for r in rows] == ["debug", "execute", "cold", "noop"] + [
        "check", "debug", "execute"] * 6
    assert len({r["revision"] for r in rows}) == 7
    observations = []
    checks = []
    roots = []
    for r in rows:
        record = [r[k] for k in ("operation", "before", "revision", "metrics", "step")]
        if r["operation"] in ("check", "cold", "noop"):
            data = json.loads(r["stdout"])
            assert data["ok"] and not data["diagnostics"]
            # Full standard stores bind coverage (hence roots) to the compiler image.
            roots.append(data["roots"])
            record.extend(data[k] for k in ("head", "bindings", "evaluated", "answers", "diagnostics", "causes", "defs", "rechecked"))
        if r["operation"] == "execute":
            assert int(r["stdout"]) == r["metrics"]["expected"]
            record.append(r["stdout"])
        if r["operation"] == "check":
            assert list(r["changes"]) == ["m0.blood"]
            checks.append(r)
        observations.append(record)
    return observations, {
        "roots": roots,
        "id": run, "cold_ms": rows[2]["elapsed_ns"] / 1e6,
        "noop_ms": rows[3]["elapsed_ns"] / 1e6,
        "checks_ms": [r["elapsed_ns"] / 1e6 for r in checks],
        "median_ms": median(r["elapsed_ns"] for r in checks) / 1e6,
        "median_peak_mib": median(r["peak_rss_bytes"] for r in checks) / 2**20,
        "rechecked": [r["rechecked_definitions"] for r in checks],
    }


def main(order):
    if not __debug__:
        raise RuntimeError("Validation requires Python assertions")
    runs = [line.split() for line in order.read_text().splitlines()]
    assert [r[0] for r in runs] == ["control", "candidate", "candidate", "control"]
    assert len({r[2] for r in runs}) == 4
    assert len({r[1] for r in runs}) == len({tuple(r[:2]) for r in runs}) == 2
    summaries = []
    for arm, digest, run in runs:
        obs, summary = session(run)
        if summaries:
            assert obs == reference, f"Different source, compiler answers or output in {run}"
        else:
            reference = obs
        summaries.append(dict(summary, arm=arm, binary_sha256=digest))
    for i, j in [(0, 3), (1, 2)]:
        assert summaries[i]["roots"] == summaries[j]["roots"], "roots changed within one build"
    deltas = [a - b for i, j in [(0, 1), (3, 2)]
              for a, b in zip(summaries[i]["checks_ms"], summaries[j]["checks_ms"], strict=True)]
    print(json.dumps(dict(sessions=summaries, control_minus_candidate_ms=deltas,
                          roots_equal_across_builds=summaries[0]["roots"] == summaries[1]["roots"],
                          median_delta_ms=median(deltas)), indent=2))


if __name__ == "__main__":
    main(Path(sys.argv[1]))
