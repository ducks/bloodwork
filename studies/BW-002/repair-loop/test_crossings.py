"""Unit tests for retry indices, ties and repeated crossings."""
from unittest import TestCase, main

from history import crossings, prefixes


class CrossingTests(TestCase):
    def test_never(self):
        for data in ([1], [1, 0, 1], [0, 0]):
            result = crossings(data)
            self.assertIsNone(result["first_upstream_lead"])
            self.assertIsNone(result["upstream_ahead_through_end"])
            self.assertEqual(result["reversals"], [])

    def test_reversal(self):
        result = crossings([10, 0, -1, -5, 9, -1, 0, -3, -4])
        self.assertEqual(result, dict(started_behind=True, first_upstream_lead=2,
                                     reversals=[2, 4, 5], upstream_ahead_through_end=7))

    def test_lost_lead(self):
        result = crossings([1, -1, 0])
        self.assertEqual(result["reversals"], [1])
        self.assertIsNone(result["upstream_ahead_through_end"])

    def test_initial_lead(self):
        result = crossings([-2, -3])
        self.assertFalse(result["started_behind"])
        self.assertEqual(result["first_upstream_lead"], 0)
        self.assertEqual(result["upstream_ahead_through_end"], 0)

    def test_no_samples(self):
        with self.assertRaises(ValueError):
            crossings([])

    def test_elapsed_and_cpu_are_separate(self):
        first = dict(user_ns=10, system_ns=1, elapsed_ns=8)
        retry = dict(user_ns=3, system_ns=2, elapsed_ns=6)
        self.assertEqual(prefixes([first, retry]), [
            dict(cpu_ns=11, elapsed_ns=8), dict(cpu_ns=16, elapsed_ns=14)])


if __name__ == "__main__":
    main()
