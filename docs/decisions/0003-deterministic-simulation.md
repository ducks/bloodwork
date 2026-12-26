# Linearize at acceptance

Accepted for milestone one.

Timestamp precision cannot order simultaneous requests. Allocate sequence numbers when processing submit events and retain them through retry. This can favor old jobs, bounded by the attempt limit.
