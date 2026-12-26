"""Render the audited retry campaign. Each panel has a separate seconds scale."""
import json
import math
import sys
from pathlib import Path

from compare import require


def render(data):
    pairs, runs = data["pairs"], data["sessions"]
    require(len(pairs) == 4 and len(runs) == 8, "expected four audited pairs")
    svg = ['<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 980 700" role="img" aria-labelledby="title desc">',
           '<title id="title">The Cost of Remembering</title>',
           '<desc id="desc">Cumulative upstream seconds minus patched seconds, starting with the first failure. '
           'Positive values favor the patch. Each line shows a separate pair. Panel scales differ.</desc>',
           '<rect width="980" height="700" fill="#FEFAF0"/>',
           '<g font-family="monospace" font-size="14" fill="#090806">',
           '<text x="32" y="38" font-size="20" font-weight="bold">BW-002   /   The Cost of Remembering</text>',
           '<text x="32" y="69">Upstream minus patched (s)   ·   Above zero favors the patch   ·   Scales vary</text>']
    for col, setup in enumerate(("test", "checked")):
        for row, key in enumerate(("cpu_ns", "elapsed_ns")):
            x, y = 76 + col * 480, 139 + row * 257
            series = []
            for pair in pairs:
                a, b = (runs[pair[k] - 1] for k in ("control", "candidate"))
                if a["trial"] != "control-" + setup:
                    continue
                require(b["trial"] == "candidate-" + setup, "different setups")
                values = [(left[key] - right[key]) / 1e9 for left, right in
                          zip(a["prefixes"], b["prefixes"], strict=True)]
                require(len(values) == 51, "expected 50 retries")
                series.append(values)
            require(len(series) == 2, "two pairs required")
            step = max(1, math.ceil(max(abs(v) for s in series for v in s) / 4))
            lo = min(-1, math.floor(min(map(min, series)) / step))
            hi = max(1, math.ceil(max(map(max, series)) / step))

            def height(value):
                return y + 164 * (hi - value / step) / (hi - lo)

            label = ("Test first" if not col else "Check first") + (" / CPU" if not row else " / Elapsed")
            svg.append(f'<text x="{x}" y="{y-18}" font-weight="bold" font-size="17">{label}</text>')
            for tick in range(lo, hi + 1):
                pos = height(tick * step)
                opacity = "1" if tick == 0 else ".2"
                svg.append(f'<text text-anchor="end" x="{x-10}" y="{pos+5:.1f}">{tick*step}</text>')
                svg.append(f'<path d="M{x} {pos:.1f}h382" stroke="#6B625D" opacity="{opacity}"/>')
            for retry in range(0, 51, 10):
                svg.append(f'<text text-anchor="middle" x="{x+382*retry/50:.1f}" y="{y+188}">{retry}</text>')
            for i, values in enumerate(series):
                points = " ".join(f"{x+382*k/50:.1f},{height(v):.1f}" for k, v in enumerate(values))
                style = 'stroke="#090806" stroke-dasharray="6 4"' if i else 'stroke="#B9000C"'
                svg.append(f'<polyline points="{points}" fill="none" stroke-width="2.4" {style}/>')
    svg += ['<text x="490" y="618" text-anchor="middle">Unchanged retries after the first failure</text>',
            '<path d="M175 660h42" stroke="#B9000C" stroke-width="3"/>',
            '<text x="230" y="665">First pair</text>',
            '<path d="M430 660h42" stroke="#090806" stroke-dasharray="6 4" stroke-width="3"/>',
            '<text x="486" y="665">Second pair (order reversed)</text>', '</g></svg>']
    return "\n".join(svg)


if __name__ == "__main__":
    print(render(json.loads(Path(sys.argv[1]).read_text())))
