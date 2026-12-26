# Campaign selection

| Profile | Modules | Private transforms per module | Trials | Warmups | Session edits |
|---|---:|---:|---:|---:|---:|
| smoke | 4 | 2 | 1 | 0 | 10 |
| standard | 12 | 8 | 3 | 1 | 25 |
| extended | 32 | 12 | 5 | 1 | 100 |
| publication | 50 | 16 | 30 | 2 | 100 |
| extreme | 1000 | 100 | 3 | 0 | 500 |

These are starting points. Resolve the actual settings with the planning
command. Select a single series when scaling up. N, 2N and 4N all have to
fit the limits for Hypertension. The default time budget intentionally
stops longer campaigns unless the operator raises it.

Project sizes microscopic through multi-million use 12, 120, 600, 1200,
6000, 12000 or 25000 modules and default to 17 transforms each. Use
--project-size for these names. Use --profile for the table above. Beyond
2000 modules, choose extreme explicitly and raise limits after inspecting
available resources. Projects with 25000 modules cannot also grow to
100000 modules. Select a single non-growth experiment. These are logical
profiles, not guaranteed source lengths or successful build sizes.

Development sessions cycle through the edit IDs in study.json. The default
local sequence focuses on one module. Feature adds a reachable module,
changes a signature, adds a test and changes a record. Maintenance covers
renames, comments, internal logic and assertions. Refactor coordinates
consumer updates. Agent deliberately introduces an error, repairs it, adds
a test and modifies an assertion. Its tests run through the ordinary runner.
No inference endpoint is involved.
