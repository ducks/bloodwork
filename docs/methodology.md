# Methodology

Write the question and falsifiable outcome first. For each fixture inspect
experiment.json and src/experiments.rs. Check and test are separate
because a selected Blood test need not reach main. The seeded negative
fixture requires an assertion failure and replay. A check rejection must
have exit 1, a negative JSON verdict and a matching semantic reason.

BW-008 holds a fixed diamond. The tests call left and right, both of which
call shared. Each trial starts from the checked-in contents with a separate
cache. Measure check twice, test twice, edit once, check and test. Restore
the edited file before the next trial.

| Label | Change |
|---|---|
| implementation | left adds 2 instead of 1 |
| interface | shared gains a defaulted u64 parameter |
| leaf | right adds 3 instead of 1 |
| shared | shared returns 2 instead of 1 |
| test | left assertion changes from > 0 to >= 1 |

In a local Nix run the implementation trial reported 5, 0 and 1 rechecked
definitions across the three checks. The initial pair of tests ran, the
repeat reported 2 cached and 0 executed, and after the edit 1 cached and
1 executed. The interface edit reported 3 rechecked and 2 tests executed.
Those are compiler counters. We have no independent instrumentation of
the compiler internals. Inspect them with this command in the run directory.

```sh
jq -c 'select(.name|startswith("008")) | [.name,.elapsed_ns,(.stdout|fromjson|{rechecked,cached,executed})]' measurements.jsonl
```

For the simulation, start from the specification and hand-derived cases
in docs/operation-soft-serve.md. Check each history before comparing.
The two bounded models have different state spaces. Comparing their
exploration times as a language ranking would be misleading.
