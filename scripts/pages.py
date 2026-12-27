"""Check local URLs and stage only the reviewed GitHub Pages files."""
import json
from hashlib import sha256
from html import escape
from string import Template
from html.parser import HTMLParser
from pathlib import Path
import shutil

SOURCE = Path("site")
BASE = "https://research.getmoist.dev/bloodwork"
TARGET = Path("dist/pages/bloodwork")
PAGES = {
    "index.html": ("Bloodwork — Moist Research", "An investigation into the computational cost of correctness."),
    "studies.html": ("Studies", "Browse Bloodwork experiments with recorded observations."),
    "operation-soft-serve.html": ("Operation Soft Serve", "Compare FIFO dispatch and failure recovery in Blood and Rust."),
    "blood-pressure.html": ("Blood Pressure", "Which tests did Blood reuse after a code change?"),
    "enum-docs.html": ("The Cost of Changing Nothing", "What a one-digit documentation edit cost Blood across 96 modules."),
    "repair-loop.html": ("The Cost of Being Wrong", "Why Blood could reuse 96 passing tests and still repeat a full import."),
    "remembering.html": ("The Cost of Remembering", "After an enum reorder, the first command in a Blood session changed which compiler build came out ahead after 50 retries."),
    "forgetting.html": ("The Cost of Forgetting", "Blood found its previous test results but could not reuse them. We traced the extra work and tested a fix on a delivery scheduler."),
    "scaling.html": ("When Does Size Matter?", "We repeated the same failed test across four project sizes. At 96 modules, the CPU lead changed hands by retry seven."),
    "bad-blood.html": ("Bad Blood", "Seven invalid programs and the diagnostics they triggered."),
    "methodology.html": ("Methodology", "How Bloodwork designs experiments, checks results and reports uncertainty."),
    "source.html": ("Source & reproduction", "Set up Bloodwork, run a study and verify the saved results."),
}
FILES = {
    "forgetting.json", "scaling.json", "assets/scale-16.svg", "assets/scale-48.svg", "assets/scale-96.svg",
    "style.css", "observations.json", "pressure.json", "enum-docs.json", "repair-loop.json",
    "assets/inter.woff2", "assets/hero.webp", "assets/inter-OFL.txt",
    "remembering.json", "assets/remembering.svg", "assets/drone.webp", "assets/drop.svg",
}


class Links(HTMLParser):
    def __init__(self):
        super().__init__()
        self.ids = set()
        self.links = set()

    def handle_starttag(self, tag, attrs):
        attrs = dict(attrs)
        if "id" in attrs:
            if attrs["id"] in self.ids:
                raise ValueError(f"Duplicate ID {attrs['id']}")
            self.ids.add(attrs["id"])
        for attribute in ("href", "src"):
            if attribute in attrs:
                self.links.add(attrs[attribute])


def main():
    layout = Template((SOURCE / "layout.html").read_text())
    rendered = {}
    for name, (title, description) in PAGES.items():
        if name != "index.html":
            title += " — Bloodwork"
        html = layout.substitute(
            base=BASE, canonical=BASE + "/" + ("" if name == "index.html" else name),
            title=escape(title), description=escape(description),
            body=(SOURCE / name).read_text().strip(),
        )
        page = Links()
        page.feed(html)
        page.close()
        for link in page.links:
            if "#" in link or not (link.startswith("https://") or link in FILES or link in PAGES):
                raise ValueError(f"{name}: invalid page link {link}")
        rendered[name] = html
    for data in sorted(f for f in FILES if f.endswith(".json")):
        json.loads((SOURCE / data).read_text())
    if TARGET.exists():
        shutil.rmtree(TARGET)
    for name in sorted(FILES):
        dest = TARGET / name
        dest.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(SOURCE / name, dest)
    for name, html in rendered.items():
        (TARGET / name).write_text(html, encoding="utf-8")
    files = {name: sha256((TARGET / name).read_bytes()).hexdigest()
             for name in sorted(FILES | rendered.keys())}
    manifest = json.dumps({"version": 1, "files": files}, indent=2) + "\n"
    (TARGET / "project.json").write_bytes(manifest.encode())
    print("project.json SHA-256", sha256(manifest.encode()).hexdigest())
    print(f"Staged {len(rendered)} pages and {len(FILES)} supporting files in {TARGET}")


if __name__ == "__main__":
    main()
