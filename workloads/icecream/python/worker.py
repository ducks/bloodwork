"""Protocol 1 worker. The Rust front end validates the scenario before launch."""
import heapq
import itertools
import json
import sys
from dataclasses import dataclass


PRIORITY = ("fail", "complete", "timeout", "submit", "cancel", "recover")


@dataclass
class Order:
    identifier: int
    duration: int
    accepted: int
    position: int
    attempts: int = 0
    waiting: bool = True


@dataclass
class Drone:
    offline: bool = False
    generation: int = 0
    active: Order | None = None


def ranks(samples):
    if not samples:
        return []
    samples.sort()
    return [samples[(len(samples) * p - 1) // 100] for p in (50, 95, 99)]


def schedule(s):
    calendar = []
    serial = itertools.count()
    orders = {}
    waiting = []
    fleet = [Drone() for _ in range(s["drones"])]
    trace, waits, latencies = [], [], []

    def enqueue(event):
        heapq.heappush(calendar, (event["at_ms"], PRIORITY.index(event["kind"]),
                                  next(serial), event))

    def place(order):
        order.waiting = True
        heapq.heappush(waiting, (order.position, order))

    def apply(now, kind, identifier, value):
        if kind == "submit":
            if identifier in orders:
                return "duplicate" if orders[identifier].duration == value else "conflict"
            order = Order(identifier, value, now, len(orders))
            orders[identifier] = order
            place(order)
            return "accepted"
        if kind == "cancel":
            order = orders.get(identifier)
            if order and order.waiting:
                order.waiting = False
                return "cancelled"
            return "ignored"

        drone = fleet[identifier - 1]
        if kind == "recover":
            if not drone.offline:
                return "ignored"
            drone.offline = False
            return "idle"
        order = drone.active
        if kind == "fail":
            if drone.offline:
                return "ignored"
            drone.offline = True
            if order is None:
                return "offline"
        elif order is None or drone.generation != value:
            return "stale"
        drone.active = None
        if kind == "complete":
            latencies.append(now - order.accepted)
            return "delivered"
        if order.attempts == s["max_attempts"]:
            return "failed"
        place(order)
        return "retry"

    for event in s["events"]:
        enqueue(event)

    now = popped = 0
    while calendar:
        if calendar[0][0] > s["until_ms"]:
            now, reason = s["until_ms"], "until"
            break
        if popped == s["max_events"]:
            reason = "event_limit"
            break
        now, _, _, event = heapq.heappop(calendar)
        popped += 1
        outcome = apply(now, event["kind"], event["id"], event["value"])
        trace.append(dict(event=event, outcome=outcome))
        if calendar and calendar[0][0] == now:
            continue

        for number, drone in enumerate(fleet, 1):
            if drone.offline or drone.active:
                continue
            # Cancelled entries stay in the heap until they reach the front.
            while waiting and not waiting[0][1].waiting:
                heapq.heappop(waiting)
            if not waiting:
                break
            _, order = heapq.heappop(waiting)
            order.waiting = False
            if not order.attempts:
                waits.append(now - order.accepted)
            order.attempts += 1
            drone.active = order
            drone.generation += 1
            trace.append(dict(event=dict(at_ms=now, kind="dispatch", id=order.identifier,
                                         value=number), outcome="dispatched"))
            for kind, delay in (("complete", order.duration), ("timeout", s["timeout_ms"])):
                enqueue(dict(at_ms=now + delay, kind=kind, id=number, value=drone.generation))
    else:
        reason = "stalled" if any(o.waiting for o in orders.values()) else "exhausted"

    return dict(trace=trace, termination=reason, final_ms=now,
                wait_ranks=ranks(waits), latency_ranks=ranks(latencies))


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit("expected one validated scenario path")
    with open(sys.argv[1], encoding="utf-8") as source:
        result = schedule(json.load(source))
    print(json.dumps(result, separators=(",", ":")))
