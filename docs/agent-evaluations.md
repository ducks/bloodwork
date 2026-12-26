# Offline evaluations

```sh
bloodwork eval list
bloodwork eval prepare 004-fifo-queue --language blood
bloodwork eval dry-run 004-fifo-queue --language blood
```

Only workspace/ is intended for an agent. It contains task.json with
the problem, public example, rubric, standard-library restriction and
budgets. The full scheduler task includes the specification and input
schema. Acceptance fixtures and mock response files stay outside.
The dry run reads a predetermined response vector, checks public and
acceptance results separately by exact JSON equality and writes
evaluation.json. A simulated pass validates plumbing only. The mocks
contain fixed answers and cannot solve new cases.

All current runs use condition A. Future studies should freeze the same
task, model version, harness version, language, sampling settings, context,
time, tokens and repair limits within each comparison. Keep test access
constant. Hash exact bytes of any supplied documents or skill.

| Condition | Additional material and tools |
|---|---|
| A | Task and public examples |
| B | A plus pinned guide |
| C | A plus official Blood skill |
| D | A plus guide and skill |
| E | D plus pinned compiler feedback |

Training exposure is unknown. Repository acceptance cases are public and
can leak into training or retrieval. Supply independently held cases to
the evaluator for future studies. A task directory and process group
provide no security isolation. Before running submissions require an
ephemeral VM or comparably reviewed sandbox, no network, read-only
toolchain, isolated writable scratch, no host credentials, bounded CPU,
memory, output, processes and time. Supply case input only via a narrow
channel. These controls have not been implemented. No submitted code runs.

schemas/evaluation.json separates provider, model, harness, token classes,
time-to-event measurements, calls, repairs, interventions and correctness.
Null means unknown. Keep costs separate until a dated pricing record and
usage semantics are available. Do not treat missing usage as zero.
