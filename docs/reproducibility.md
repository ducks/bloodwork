# Reproducing a run

1. Use results verify ID with the original CLI version. The inventory
   covers every file except checksums.json itself. Verification recomputes
   the summary from JSONL. Checksums detect changes, not provenance.
2. Read the environment revision, dirty flag, compiler fingerprints and
   config. Recover exact inputs using the hashes in metadata.json. A
   null revision or dirty tree requires a separate source snapshot.
3. Restore Cargo.lock, flake.lock and the source, run nix develop and
   make setup. Check doctor. Match architecture, optimization mode and
   host conditions. Set --output to a fresh directory.
4. Run the reproduction command in report.md from the checkout. For an
   external scenario point --scenario to the bundle's case-0.json.
   Inspect raw streams before comparing summaries.
5. Use bloodwork results compare A B with both IDs under one output root.
   Definitions, config and input hashes must match. Environment differences
   produce a warning. The comparison is descriptive.

Time fields ending in _ns are nanoseconds. Metadata uses UTC Unix seconds.
IDs combine Unix nanoseconds and process ID with exclusive directory
creation. Local bundles are ignored by Git. Sanitized reviewed copies
may be placed in published/ and read with --output published. Preserve
the original privately when redactions require a new inventory.
