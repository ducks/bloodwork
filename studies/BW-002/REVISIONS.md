# Revising an existing comment

Does the marker effect persist when only the text changes? Does
visibility matter? Expect longer triple-slash checks in both Blood
conditions. No directional prediction for visibility or Cargo.

Use a four-module heart, seed 42, one warmup and four measured blocks.
BIAS is read only inside the hub even when exported. Visibility changes
between conditions, never during a trial. Use explicit priv in Blood,
default private in Rust and pub in both. Visibility keywords differ in
length. Ordinary comments use two spaces after // to align the text.

| Edit | Visibility | Marker |
|---|---|---|
| E22 | private | // |
| E23 | private | /// |
| E24 | public | // |
| E25 | public | /// |

Each arm begins with Adjustment A above BIAS, followed by a cold and
unchanged check. Change A to B, check again and validate the program
in a separate store. Use fresh projects per arm. Order the four arms
by a balanced Latin square. Pair by language and measured block, using
only complete validated blocks. Report medians of within-block differences
for marker, visibility and their interaction (public marker penalty minus
private marker penalty). Inspect rechecked counts separately.

```sh
make pressure-revisions TOPOLOGY=heart FLAGS="--iterations 4 --warmup 1"
```
