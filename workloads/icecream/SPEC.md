# Operation Soft Serve, protocol 1

Time is unsigned integer milliseconds from zero. Inputs conform to
schemas/scenario.json. Drones are numbered 1 through drones, initially idle.
Order IDs are independent positive integers. Event kind uses these names,
in ascending priority. Break ties by insertion index, with all input events
inserted before any automatic events.

|kind|id|value|Effect|
|---|---|---|---|
|fail|drone|0|Go offline, break any current attempt|
|complete|drone|generation|Deliver only the matching active attempt|
|timeout (internal)|drone|generation|Break only the matching attempt|
|submit|order|duration in ms|Accept once|
|cancel|order|0|Cancel only a placed order|
|recover|drone|0|Return offline drone to idle|

The first submit processed for an ID linearizes acceptance. Allocate a
one-based sequence there, independent of producer arrival. Repeating its
duration is a duplicate. A different duration emits conflict and leaves the
original untouched. Invalid drone IDs reject the whole input. Redundant
recoveries, failures and ineligible cancellations have no effect. Unmatched
completions and timeouts count as stale. A matching explicit completion is
authoritative, even early. Failure beats completion, completion beats timeout.

After **all** events at a time, repeatedly dispatch the placed order with
least (accepted_at,sequence) to the idle drone with smallest number. Increment
attempt count and drone generation. Schedule completion at now + duration
and timeout at now + timeout_ms, in that order. Never remove obsolete timers.
Placed becomes dispatched, or cancelled by request. Dispatched becomes
delivered on success. On break it becomes failed at max_attempts, otherwise
placed with its original key. No preemption. Drone becomes idle after delivery
or timeout, offline after failure. Delivered, failed and cancelled are terminal.

Process the calendar through until_ms inclusive. Stop at until_ms if later
events exist, otherwise at the last processed event (zero for empty).
With empty calendar report stalled if placed work remains, exhausted otherwise.
max_events counts calendar pops including stale events, excluding dispatches.
Stop before a further pop, including mid-batch, with event_limit. Complete
dispatch for any finished batch. Bounds are 2000 inputs, 64 drones, 8 attempts,
1,000,000 ms durations, 1,000,000,000 ms external times and 100000 pops.
Even serial retries finish scheduling below 34 billion ms. Use u64 internally,
reject out-of-range input before scheduling.

## Public evidence

The scheduler emits trace records (at_ms,kind,id,value,outcome) plus
termination and final_ms. Dispatch uses order ID and drone number. The
generation is the ordinal dispatch on that drone. A shared independent
observer checks every transition against the input and materializes JSON
orders in acceptance order, drones in numeric order, histories, counts and
metrics. Zero means absent for active IDs. Lifecycle times can be null.
Full traces are optional in the CLI and retained in bundles.

Accepted, dispatched (unique ever assigned), delivered, cancelled, failed
and pending (placed + active) count orders. Attempts count dispatches.
Retries count second and subsequent dispatches. Timeouts count matching
expirations. Queue depth counts placed only, maximum sampled after every
transition. Queue wait is acceptance to first dispatch among ever dispatched.
Latency is acceptance to delivery among delivered. Means and rates use exact
[numerator,denominator] ratios. Nearest rank p is sorted[ceil(p*N/100)-1],
with null for empty populations. This selects actual samples, unlike bucket
interpolation from a monitoring histogram. Throughput is deliveries per
simulated second through final_ms including stale timers. Fleet utilization
is active drone-ms divided by drones * final_ms including offline time.
Undefined ratios are null. No wall time enters these results.

Both candidates also emit wait_ranks and latency_ranks, each either an
empty array or the three values for 50, 95 and 99 percent. Replay checks
both arrays before normalizing empty samples to null.
