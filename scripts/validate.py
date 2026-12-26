"""Validate committed protocols and fresh CLI output using JSON Schema 2020-12."""
import json
from pathlib import Path
import subprocess
import tempfile

from jsonschema import Draft202012Validator as Validator

schemas = {}
for path in sorted(Path("schemas").glob("*.json")):
    schema = json.loads(path.read_text())
    Validator.check_schema(schema)
    schemas[path.stem] = Validator(schema)


def check(name, path):
    schemas[name].validate(json.loads(path.read_text()))


for path in Path("experiments").glob("*/experiment.json"):
    check("experiment", path)
for path in Path("workloads/icecream/scenarios").glob("*.json"):
    check("scenario", path)

with tempfile.TemporaryDirectory() as tmp:
    def cli(*args):
        return json.loads(subprocess.check_output(
            ["target/debug/bloodwork", *args, "--output", tmp]
        ))

    schemas["simulation"].validate(cli("workloads", "run", "icecream", "--trace"))
    for path in sorted(Path("evaluations/tasks").glob("*.json")):
        check("task", path)
        data = cli("eval", "dry-run", path.stem)
        schemas["evaluation"].validate(data["evaluation"])
    for bundle in Path(tmp).iterdir():
        for name in ["environment", "metadata"]:
            check(name, bundle / (name + ".json"))
        for row in (bundle / "measurements.jsonl").read_text().splitlines():
            schemas["measurement"].validate(json.loads(row))
