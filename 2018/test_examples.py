"""Run each day's script on the puzzle's own example and check what it prints."""

import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

YEAR = Path(__file__).parent


class ExamplesTest(unittest.TestCase):
    def run_day(self, day, example):
        # The scripts read dayN-input.txt from the current folder.
        with tempfile.TemporaryDirectory() as folder:
            shutil.copy(YEAR / "examples" / example, Path(folder) / f"day{day}-input.txt")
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
