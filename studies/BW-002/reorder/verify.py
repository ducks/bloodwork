"""Validate a complete run against the expected source, output and test failure."""

import hashlib
import json
import re
import sys
from pathlib import Path


def require(condition, message):
    if not condition:
        raise ValueError(message)


def verify(root):
    files = sorted(Path(__file__).parent.glob("*.blood"))
    base = {p.name: p.read_bytes() for p in files}
    answers = {}
    rows = []
    for step in "initial noop docs reverse repeat restore fresh-reverse".split():
        folder = root / step
        reverse = step in {"reverse", "repeat", "fresh-reverse"}
        version = "B" if step not in {"initial", "noop"} else "A"
        color = base["color.blood"].replace(b"Palette A", f"Palette {version}".encode())
        if reverse:
            color = color.replace(b"Red(u64), Blue(u64)", b"Blue(u64), Red(u64)")
        sources = {**base, "color.blood": color}
        hashes = {f"./{k}": hashlib.sha256(v).hexdigest() for k, v in sources.items()}
        actual = (folder / "sources.sha256").read_text().splitlines()
        require(sorted(actual) == sorted(f"{v}  {k}" for k, v in hashes.items()), folder)
        for verb in ("test", "check", "build", "run"):
            expected = int(verb == "test" and reverse)
            require(int((folder / f"{verb}.exit").read_text()) == expected, (step, verb))
        output = "blue\n" if reverse else "red\n"
        require((folder / "stdout").read_text() == output, (step, "stdout"))
        check = json.loads((folder / "check.json").read_text())
        build = json.loads((folder / "build.json").read_text())
        require(check["ok"] and build["ok"], step)
        key = (version, reverse)
        require(answers.setdefault(key, check["answers"]) == check["answers"], step)
        paths = {}
        for verb in ("test", "check", "build"):
            profile = (folder / f"{verb}.log").read_text()
            pattern = rf"^admit verb={verb} path=(\w+) edits=(\d+)$"
            matches = re.findall(pattern, profile, re.M)
            if not matches:
                paths[verb] = None
                continue
            require(len(matches) == 1, (step, verb, "missing or ambiguous profile"))
            path, edits = matches[0]
            paths[verb] = dict(path=path, edits=int(edits))
        tests = json.loads((folder / "test.json").read_text())
        choices = {c["name"]: c for c in tests["choices"]}
        order = choices["probe.red precedes blue"]
        other = choices["probe.unrelated arithmetic"]
        cached = int(order["cached"]) + int(other["cached"])
        require(len(tests["choices"]) == tests["picked"] == 2, step)
        require(tests["cached"] == cached and tests["executed"] == 2 - cached, step)
        require(tests["passed"] == 2 - int(reverse) and tests["failed"] == int(reverse), step)
        require(tests["ok"] == (not reverse) and tests["exit_code"] == int(reverse), step)
        require(other["observation"]["stop"] == "Complete", step)
        obs = order["observation"]
        if reverse:
            require(obs["stop"] == "Failed" and "assert failed in probe:probe.red precedes blue" in obs["detail"], step)
        else:
            require(obs["stop"] == "Complete", step)
        if step in {"initial", "fresh-reverse"}:
            require(cached == 0, (step, "unexpected reuse on fresh test"))
        rows.append(dict(step=step, compiler=tests["compiler_hash"], paths=paths,
                         test_head=tests["head"], evaluated=tests["evaluated"],
                         rechecked=check["rechecked"],
                         executed=tests["executed"], cached=cached,
                         order_cached=order["cached"], order_cone=order["cone"],
                         failed=tests["failed"], output=output.strip()))
    require(len({r["compiler"] for r in rows}) == 1, "compiler changed")
    return rows


if __name__ == "__main__":
    print(json.dumps(verify(Path(sys.argv[1])), indent=2))
