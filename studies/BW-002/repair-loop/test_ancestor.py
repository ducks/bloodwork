"""Keep a missing trace distinguishable from a measured cache miss."""
from unittest import TestCase, main

from ancestor import trace


class Ancestor(TestCase):
    def test_parent_trace(self):
        event = ("bw-parent mode=off gen=2 opened=1 at_owner=true workspace=false "
                 "attached=false ancestor=false borrowed=false\n")
        log = ("admit verb=test path=checkout_edit edits=1\n"
               "query files=97 checks=675 producers=3870 pages=62\n"
               "replay ready_lookups=0 proof_reads=0 proof_hits=0\n")
        row = dict(stderr=event+log, tests=dict(cached=0))
        observed = trace(row, "off")
        self.assertFalse(observed["parent"]["attached"])
        self.assertEqual(observed["parent"]["opened"], 1)
        self.assertEqual(observed["proof_reads"], 0)
        with self.assertRaises(ValueError):
            trace(row, "on")
        for prefix in ("", event+event):
            with self.assertRaises(ValueError):
                trace(dict(row, stderr=prefix+log), "off")


if __name__ == "__main__":
    main()
