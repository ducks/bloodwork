"""Mutation checks against a completed prototype campaign, using copies."""

import sys
from pathlib import Path
from unittest.mock import patch
from copy import deepcopy

import compare


def validate_pair(folder):
    data = compare.compare(folder)
    original = data["candidate"]
    for key, value in (("exit", 0), ("revision", "stale"), ("evaluated", "stale")):
        modified = deepcopy(original)
        modified["rows"][2][key] = value
        with patch.object(compare, "load", side_effect=[data["control"], modified]):
            try:
                compare.compare(folder)
            except ValueError:
                continue
            raise AssertionError(key)
    print("Rejected exit, revision and evaluated mutations")


if __name__ == "__main__":
    validate_pair(Path(sys.argv[1]))
