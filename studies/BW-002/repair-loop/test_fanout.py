"""Negative controls for the fanout evidence checks."""
from unittest import TestCase, main

from factors import check_cones
from profile_fanout import counters


class Fanout(TestCase):
    def test_wrong_cone_with_correct_count(self):
        metrics = dict(enum_users=2, enum_user_modules=[0, 13])
        base = {f"probe.batch{i}": ("base", "Complete") for i in range(96)}
        base["probe.m0.fixed priority"] = ("before", "Complete")
        after = dict(base)
        after["probe.m0.fixed priority"] = ("after", "Failed")
        after["probe.batch0"] = after["probe.batch13"] = ("changed", "Complete")
        evidence = [("a", base), ("b", after)]
        self.assertEqual(len(check_cones(metrics, evidence, 2)), 3)
        after["probe.batch13"], after["probe.batch14"] = after["probe.batch14"], after["probe.batch13"]
        with self.assertRaises(ValueError):
            check_cones(metrics, evidence, 2)

    def test_require_one_profile(self):
        line = "admit verb=test path=checkout_edit edits=1\nquery files=97 checks=3 producers=18 pages=268\n"
        for log in ("", line + line):
            with self.assertRaises(ValueError):
                counters(dict(stderr=log))
        self.assertEqual(counters(dict(stderr=line, tests=dict(cached=96)))["checks"], 3)


if __name__ == "__main__":
    main()
