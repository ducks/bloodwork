# Blood Pressure

An investigation into compiler performance under sustained development workloads.

We compared Blood and Cargo on deterministic Rust and Blood projects with
eight dependency topologies. On one Linux machine a private multiplier edit
had a median check time of 24.52 ms for Blood and 37.23 ms for Cargo across
three trials. A private constant edit took 431.34 ms and 36.78 ms respectively.
The same drivers spent 23.47 s and 3.81 s checking 100 successive revisions
in one fixed sequence. These results motivate a closer look at edit type
and cache reuse. They cannot establish a general ranking. FINDINGS.md gives
the evidence ledger and METHODOLOGY.md specifies the measurement boundary.
