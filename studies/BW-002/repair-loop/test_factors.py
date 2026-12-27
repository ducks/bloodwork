"""Check direction, units and interaction signs independently of the campaign."""
from unittest import TestCase, main

from factors import compare_pair, effects


class Factors(TestCase):
    def test_additive(self):
        cost = {(4, 4): 10, (4, 96): 7, (96, 4): 30, (96, 96): 27}
        self.assertEqual(effects(cost), dict(module_effect_ns=[20, 20],
                                             group_effect_ns=[-3, -3], interaction_ns=0))

    def test_interaction(self):
        cost = {(4, 4): 1, (4, 96): 2, (96, 4): 3, (96, 96): 9}
        self.assertEqual(effects(cost), dict(module_effect_ns=[2, 7],
                                             group_effect_ns=[1, 6], interaction_ns=5))

    def test_separate_initial_saving(self):
        def trace(start, step):
            return dict(prefixes=[dict(cpu_ns=start+i*step, elapsed_ns=100+i) for i in range(51)])
        pair = compare_pair(trace(90, 5), trace(50, 7))
        self.assertEqual(pair["cpu_ns"]["first_saving"], 40)
        self.assertEqual(pair["cpu_ns"]["final_saving"], -60)
        self.assertEqual(pair["cpu_ns"]["extra_per_retry"], 2)
        self.assertEqual(pair["cpu_ns"]["crossings"]["first_upstream_lead"], 21)
        self.assertIsNone(pair["elapsed_ns"]["crossings"]["first_upstream_lead"])


if __name__ == "__main__":
    main()
