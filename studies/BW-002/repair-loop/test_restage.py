"""Check restage comparison direction and separation of diagnostic runs."""
from unittest import TestCase, main

from restage import savings, validate_config


class Restage(TestCase):
    def test_profiles_are_separate(self):
        p = dict(experiment="repair-loop", functions=4, modules=96, test_groups=96,
                 enum_users=96, retries=3)
        config = dict(seed=42, language="blood", warmup=0, iterations=1, pressure=p)
        validate_config(config, False)
        p["query_profile"] = True
        with self.assertRaises(ValueError):
            validate_config(config, False)
        with self.assertRaises(ValueError):
            validate_config(config, True)
        p["retries"] = 1
        validate_config(config, True)
        p["prime_check"] = True
        with self.assertRaises(ValueError):
            validate_config(config, True)

    def test_reuse_workload(self):
        config = dict(seed=42, language="blood", warmup=0, iterations=1,
                      pressure=dict(experiment="repair-loop", functions=4, modules=96,
                                    test_groups=96, enum_users=1, retries=3))
        validate_config(config, False, 1)
        with self.assertRaises(ValueError):
            validate_config(config, False, 96)

    def test_reversed_order_and_per_retry_units(self):
        def session(arm, first, retries):
            def cost(n):
                return dict(cpu_ns=n, elapsed_ns=2*n)
            return dict(arm=arm, first=cost(first), retries=cost(retries), total=cost(first+retries))
        rows = [session("restage", 20, 30), session("candidate", 15, 39), session("control", 40, 27)]
        result = savings(rows)
        self.assertEqual(result["candidate"]["first"]["cpu_ns"], -5)
        self.assertEqual(result["candidate"]["retries"]["cpu_ns"], 3)
        self.assertEqual(result["candidate"]["total"]["elapsed_ns"], 8)
        self.assertEqual(result["control"]["retries"]["cpu_ns"], -1)
        with self.assertRaises(ValueError):
            savings(rows[:2])
        with self.assertRaises(ValueError):
            savings(rows, "reuse")
        reuse = session("reuse", 14, 30)
        comparison = savings([reuse] + rows, "reuse")
        self.assertEqual(comparison["restage"]["first"]["cpu_ns"], 6)
        self.assertEqual(comparison["candidate"]["retries"]["cpu_ns"], 3)
        self.assertEqual(comparison["control"]["total"]["elapsed_ns"], 46)
        with self.assertRaises(ValueError):
            savings([reuse, reuse] + rows, "reuse")


if __name__ == "__main__":
    main()
