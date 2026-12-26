"""Validate staged BW-002 publication data without invoking compilers."""
import json
from pathlib import Path
import xml.etree.ElementTree as ET
from jsonschema import Draft202012Validator

def read(path):
    return json.loads(path.read_text())

schemas = {p.stem: Draft202012Validator(read(p)) for p in Path("schemas").glob("*.json")}
bundles = list(Path("dist/BW-002").glob("*/study.json"))
assert bundles
for study in bundles:
    root = study.parent
    assert read(study)["run"] == root.name
    models = read(root / "workloads.json")
    for model in models.values():
        if model.get("workload") != "BW-001":
            schemas["compiler-workload"].validate(model)
    rows = read(root / "measurements.json")
    assert rows
    for row in rows:
        schemas["measurement"].validate(row)
        assert not {"stdout", "stderr", "argv", "data"}.intersection(row)
        if row.get("study"):
            for name in ["compiler-measurement", "compiler-edit"]:
                schemas[name].validate(row)
            assert row["workload"] in models
    for svg in root.glob("charts/*.svg"):
        assert ET.parse(svg).getroot().tag.endswith("svg")
        assert read(svg.with_suffix(".json"))["series"]
    for path in root.rglob("*"):
        if path.is_file():
            for private in [str(Path.home()), str(Path.cwd())]:
                assert private not in path.read_text(), path
    print(root.name, len(rows), "records checked")
