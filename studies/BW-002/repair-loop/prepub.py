"""Collect five mirrored blocks from a clean checkout. Run from the repository root."""
import hashlib
import json
import os
from pathlib import Path
import resource
import signal
import subprocess as sp
import sys
import tempfile
import time

from compare import require

HERE = Path(__file__).resolve().parent
CLI = Path("target/debug/bloodwork").resolve()
SOURCE = Path("workloads/icecream/blood")
ARMS = ("control", "candidate", "restage", "reuse")


def sha(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def schedule():
    # Four cyclic rows of a balanced Latin square, then the original order.
    for i, indices in enumerate(((0, 1, 3, 2), (1, 2, 0, 3), (2, 3, 1, 0),
                                 (3, 0, 2, 1), (0, 1, 2, 3))):
        arms = [ARMS[k] for k in indices]
        for case in (("96", "soft", "1") if i % 2 == 0 else ("1", "soft", "96")):
            sequence = [a for a in arms if case != "soft" or a in ("control", "reuse")]
            for arm in sequence + sequence[::-1]:
                yield i + 1, case, arm
    for case in ("96", "1", "soft"):
        for arm in (ARMS if case != "soft" else ("control", "reuse")):
            yield 0, case, arm


def command(cmd, **kwargs):
    return sp.check_output(cmd, text=True, **kwargs).strip()


def invoke(src, env):
    before = resource.getrusage(resource.RUSAGE_CHILDREN)
    start = time.monotonic_ns()
    cmd = ["blood", "--json", "test"]
    with sp.Popen(cmd, cwd=src, env=env, stdout=sp.PIPE, stderr=sp.PIPE,
                  text=True, start_new_session=True) as proc:
        try:
            stdout, stderr = proc.communicate(timeout=120)
        except sp.TimeoutExpired:
            os.killpg(proc.pid, signal.SIGKILL)
            stdout, stderr = proc.communicate()
            stderr += "\nTIMEOUT"
    elapsed = time.monotonic_ns() - start
    after = resource.getrusage(resource.RUSAGE_CHILDREN)
    return dict(argv=cmd, exit=proc.returncode, elapsed_ns=elapsed,
                user_ns=round(1e9*(after.ru_utime-before.ru_utime)),
                system_ns=round(1e9*(after.ru_stime-before.ru_stime)),
                stdout=stdout, stderr=stderr)


def soft(path, env, profile):
    with tempfile.TemporaryDirectory() as tmp, path.open("x") as log:
        src = Path(tmp) / "src"
        src.mkdir()
        for name in ("main.blood", "package.blood"):
            (src / name).write_bytes((SOURCE / name).read_bytes())
        sp.run(["git", "apply", str(HERE / "soft-serve.patch")], cwd=src, check=True)
        main = src / "main.blood"
        ordered = main.read_text()
        require(ordered.count("Fail, Complete, Timeout,") == 1, "unexpected scheduler")
        broken = ordered.replace("Fail, Complete, Timeout,", "Fail, Timeout, Complete,")
        env["BLOOD_CACHE_DIR"] = str(Path(tmp) / "cache")
        if profile:
            env["BLOOD_QUERY_PROFILE"] = "1"
        for step in range(3 if profile else 5):
            if step == 1:
                main.write_text(broken)
            revision = sha(main)
            row = invoke(src, env)
            print(json.dumps(dict(row, step=step, revision=revision)), file=log, flush=True)
            require(row["exit"] == int(step > 0) and sha(main) == revision, "unexpected test exit or edit")
            result = json.loads(row["stdout"])
            require(result["failed"] == int(step > 0) and result["executed"] == 1,
                    "deadline assertion did not execute")


def collect(pair, third, fourth):
    require(not command(["git", "status", "--porcelain"]), "dirty checkout")
    paths = dict(control=pair/"control", candidate=pair/"candidate",
                 restage=third/"candidate", reuse=fourth/"candidate")
    out = Path(tempfile.mkdtemp(prefix="prepub.", dir="results"))
    print(out, flush=True)
    env = dict(os.environ, BLOOD_THREADS="4", BLOOD_JOBS="4", BLOOD_OFFLINE="1",
               BLOOD_DAEMON="0", BLOOD_TOOLCHAIN="local", BLOOD_TOOLCHAIN_AUTO="0", BLOOD_CALLS="off")
    for name in ("BLOOD_DB", "BW_ANCESTOR", "BLOOD_QUERY_PROFILE", "BLOOD_TEST_PROFILE",
                 "BLOOD_CACHE_DIR", "BLOOD_NO_VERDICT_CACHE", "BLOOD_TEST_VM"):
        env.pop(name, None)
    inputs = [Path("Cargo.lock"), Path("flake.lock"), *SOURCE.glob("*.blood"),
              *HERE.glob("*.patch"), *HERE.glob("*.py")]
    meta = dict(revision=command(["git", "rev-parse", "HEAD"]), harness=sha(CLI),
                compilers={a: sha(p) for a, p in paths.items()},
                inputs={str(p.resolve().relative_to(Path.cwd())): sha(p) for p in inputs})
    (out/"manifest.json").write_text(json.dumps(meta, indent=2))
    errors = []
    for index, (block, case, arm) in enumerate(schedule()):
        prefix = out / f"{index:03}-{case}-{arm}"
        entry = dict(index=index, block=block, case=case, arm=arm, load=os.getloadavg(),
                     started=time.time_ns())
        trial = dict(env, PATH=f"{paths[arm]}-bin:{env['PATH']}")
        try:
            if case == "soft":
                soft(prefix.with_suffix(".jsonl"), trial, block == 0)
            else:
                args = [str(CLI), "study", "run", "BW-002", "--experiment", "repair-loop",
                        "--language", "blood", "--profile", "smoke", "--seed", "42", "--modules",
                        "96", "--functions", "4", "--test-groups", "96", "--enum-users", case,
                        "--timeout", "120", "--warmup", "0", "--iterations", "1", "--retries",
                        "3" if block else "1"]
                if not block:
                    args.append("--query-profile")
                proc = sp.run(args, env=trial, text=True, capture_output=True)
                prefix.with_suffix(".log").write_text(proc.stdout + proc.stderr)
                entry["run"] = json.loads(proc.stdout)["id"]
                proc.check_returncode()
                command([str(CLI), "results", "verify", entry["run"]], env=trial)
        except Exception as exc:
            entry["error"] = str(exc)
            errors.append(index)
        with (out/"order.jsonl").open("a") as log:
            print(json.dumps(entry), file=log)
        print(index, block, case, arm, entry.get("error", "ok"), flush=True)
        require(not errors, "invalid session retained, stop before further timing")
    require(not command(["git", "status", "--porcelain"]), "worktree drift")
    require(meta["compilers"] == {a: sha(p) for a, p in paths.items()}, "compiler drift")


if __name__ == "__main__":
    collect(*(Path(arg).resolve() for arg in sys.argv[1:]))
