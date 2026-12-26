# Local investigation note · comment edit latency

Question for compiler maintainers, pending independent replication. Is an
extra validation path expected for a triple-slash comment attached to an
exported constant? This is a performance observation, with no demonstrated
correctness failure. Do not file it without checking a newer toolchain.

Reproduce with the pinned x86_64 Linux archive and provisioned Rust CLI.
Set TMPDIR to a directory outside any Git checkout. Do not compare results
from different filesystems.

```sh
make build
export PATH="$PWD/.tools:$PWD/target/debug:$PATH"
for edit in E03 E04; do
    bloodwork study run BW-002 --language blood --edit "$edit" --iterations 3
    id=$(bloodwork study report BW-002 --json | jq -r .id)
    jq -c 'select(.operation=="check") |
       [.edit,.elapsed_ns,.rechecked_definitions,.changes]' "results/$id/measurements.jsonl"
done
```

Both command sequences begin with four generated modules and a fresh
project cache for every trial. The changed file is m0.blood. Both insert a
single comment between the namespace and OFFSET. The payload differs too,
so one follow-up should keep the comment text identical and vary only the
third slash. Compare against the E03 and E04 observations in FINDINGS.md.
If the delay persists, collect a separate --self-profile-json pass to avoid
mixing profiling overhead into the original measurements.
