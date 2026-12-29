import unittest

from worker import ranks, schedule


def run_case(*events, limit=100):
    return schedule(dict(drones=1, timeout_ms=5, max_attempts=2, until_ms=50,
                         max_events=limit, events=[
                             dict(at_ms=t, kind=k, id=i, value=v)
                             for t, k, i, v in events]))


class SchedulerTests(unittest.TestCase):
    def test_failure_beats_completion_and_old_timer_is_stale(self):
        h = run_case((0, "submit", 8, 3), (3, "recover", 1, 0), (3, "fail", 1, 0))
        self.assertEqual([r["outcome"] for r in h["trace"]], [
            "accepted", "dispatched", "retry", "stale", "idle", "dispatched",
            "stale", "delivered", "stale"])
        self.assertEqual(h["latency_ranks"], [6, 6, 6])

    def test_deadline(self):
        h = run_case((0, "submit", 1, 5))
        self.assertEqual([r["outcome"] for r in h["trace"][-2:]], ["delivered", "stale"])

    def test_batch_limit_and_fifo(self):
        events = [(0, "submit", 8, 2), (0, "submit", 2, 1)]
        h = run_case(*events, limit=1)
        self.assertEqual(h["termination"], "event_limit")
        self.assertEqual(len(h["trace"]), 1)
        self.assertEqual(run_case(*events, limit=2)["trace"][-1]["event"]["id"], 8)

    def test_cancellation_and_retry_order(self):
        h = run_case((0, "submit", 9, 6), (1, "submit", 2, 1),
                     (1, "submit", 3, 2), (2, "cancel", 2, 0))
        self.assertEqual([r["event"]["id"] for r in h["trace"]
                          if r["outcome"] == "dispatched"], [9, 9, 3])

    def test_ranks(self):
        self.assertEqual(ranks([]), [])
        self.assertEqual(ranks(list(range(100, 0, -1))), [50, 95, 99])
