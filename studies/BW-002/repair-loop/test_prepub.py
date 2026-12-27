"""Controls for balance, trial separation, and paired savings."""
from collections import Counter
import json
import unittest

from prepub import ARMS, schedule
from prepub_report import contrasts, session, validate_rows


class Prepub(unittest.TestCase):
    def test_mirrored(self):
        rows = list(schedule())
        self.assertEqual(Counter(b for b, _, _ in rows), {0: 10, **{i: 20 for i in range(1, 6)}})
        for b in range(1, 6):
            for case in ("1", "96", "soft"):
                order = [a for block, c, a in rows if block == b and case == c]
                arms = ("control", "reuse") if case == "soft" else ARMS
                self.assertEqual(order, order[::-1])
                self.assertEqual(Counter(order), Counter(arms*2))

    def test_total_excludes_setup(self):
        group = []
        for index, (block, case, arm) in enumerate(schedule()):
            if block == 0:
                continue
            base = dict(index=index, block=block, case=case, arm=arm, load=[1])
            cost = 1 if arm == "reuse" else 3
            rows = [dict(user_ns=10**9, system_ns=0, elapsed_ns=10**9)] + [
                dict(user_ns=cost*10**6, system_ns=0, elapsed_ns=cost*2*10**6)]*4
            group.append(session(base, rows, False))
        results = contrasts(group)
        self.assertEqual(len(results), 35)
        self.assertEqual(results[0]["mean_retry_cpu_ms"], 2)
        self.assertEqual(results[0]["through_retry1_elapsed_ms"], 8)
        self.assertEqual(results[0]["total_elapsed_ms"], 16)
        self.assertAlmostEqual(results[0]["total_elapsed_pct"], 100*2/3)
        with self.assertRaises(ValueError):
            contrasts(group[1:])

    def test_deadline_failure_is_specific(self):
        rows = []
        for i in range(5):
            broken = bool(i)
            obs = dict(stop="Failed" if broken else "Complete",
                       detail='assert failed "failed" != "delivered"' if broken else "")
            key = "after" if broken else "before"
            value = dict(compiler_hash="compiler", executed=1, cached=0, head=key, evaluated=key,
                         generation=1+int(broken), passed=int(not broken), failed=int(broken),
                         ok=not broken, choices=[dict(name="soft.simultaneous deadline",
                         cached=False, cone=key, observation=obs)])
            rows.append(dict(step=i, exit=int(broken), argv=["blood", "--json", "test"],
                             user_ns=1, system_ns=1, elapsed_ns=1, stdout=json.dumps(value),
                             stderr="", revision=key))
        args = ("soft", False, ("before", "after"))
        self.assertTrue(validate_rows(rows, *args)[2])
        rows[-1]["stdout"] = rows[-1]["stdout"].replace("delivered", "cancelled")
        with self.assertRaises(ValueError):
            validate_rows(rows, *args)


if __name__ == "__main__":
    unittest.main()
