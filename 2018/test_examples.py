"""Run each day's script on the puzzle's own example and check what it prints.

Examples are loaded from the local, gitignored inputs/ folder. A missing one is
skipped, or fails if AOC_REQUIRE_INPUTS=1.
"""

import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

YEAR = Path(__file__).parent


class ExamplesTest(unittest.TestCase):
    def run_day(self, day, example):
        source = YEAR / "inputs" / example
        if not source.exists():
            if os.environ.get("AOC_REQUIRE_INPUTS") == "1":
                self.fail(f"missing required input {source}")
            self.skipTest(f"{source} not found")
        # The scripts read dayN-input.txt from the current folder.
        with tempfile.TemporaryDirectory() as folder:
            shutil.copy(source, Path(folder) / f"day{day}-input.txt")
            result = subprocess.run(
                [sys.executable, YEAR / f"day{day}" / f"day{day}.py"],
                cwd=folder,
                capture_output=True,
                text=True,
                check=True,
                timeout=60,
            )
        return result.stdout.splitlines()

    def test_day1_part2(self):
        self.assertIn("Repeated Total: 2", self.run_day(1, "1-test.txt"))

    def test_day2_part1(self):
        output = self.run_day(2, "2-test.txt")
        self.assertIn("TwoLetters: 4", output)
        self.assertIn("ThreeLetters: 3", output)

    def test_day2_part2(self):
        output = self.run_day(2, "2-2-test.txt")
        self.assertIn("ID1: fghij", output)
        self.assertIn("ID2: fguij", output)

    def test_day3(self):
        output = self.run_day(3, "3-test.txt")
        self.assertIn("claimedTwice: 4", output)
        self.assertIn("No Overlap Claim: 3", output)


if __name__ == "__main__":
    unittest.main()
