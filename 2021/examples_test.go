// Package examples runs each day's program on the puzzle's own example.
package examples

import (
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"
)

// The programs print more than the answers, so each entry lists the lines to look for, in order.
var examples = []struct {
	day      string
	expected []string
}{
	{"1", []string{"increase count: 7", "increase count: 5"}},
	{"2", []string{"Part1", "Multiplied: 150", "Part2", "Multiplied: 900"}},
	{"3", []string{"Part1", "Multiplied: 198", "Part2", "Multiplied: 230"}},
	{"4", []string{"Part1", "Multiplied: 4512", "Part2", "Multiplied: 1924"}},
	{"5", []string{"Part1", "Overlaps: 5", "Part2", "Overlaps: 12"}},
	{"6", []string{"Part1", "LaternFishCount: 5934", "LaternFishCount: 5934", "Part2", "LaternFishCount: 26984457539"}},
	{"7", []string{"Part1", "Min Fuel Cost (Brute Force) 37", "Part2", "Min Fuel Cost (Brute Force) 168"}},
	{"8", []string{"Total Unique Output Digits 26", "Entry Output Summation 61229"}},
	{"9", []string{"Risk Level: 15", "Largest 3 Basin Sizes (Multiplied): 1134"}},
	{"10", []string{"Corrupt NavLines Score: 26397", "Completion NavLines Median Score: 288957"}},
}

func TestExamples(t *testing.T) {
	for _, example := range examples {
		t.Run("day"+example.day, func(t *testing.T) {
			t.Parallel()
			input := openExample(t, example.day+"-test.txt")
			defer func() { _ = input.Close() }()

			command := exec.Command("go", "run", "./day"+example.day)
			command.Stdin = input
			var stderr strings.Builder
			command.Stderr = &stderr
			output, err := command.Output()
			if err != nil {
				t.Fatalf("%v\n%s", err, stderr.String())
			}

			remaining := example.expected
			for line := range strings.Lines(string(output)) {
				// Collapse the double spaces some days print.
				line = strings.Join(strings.Fields(line), " ")
				if len(remaining) > 0 && line == remaining[0] {
					remaining = remaining[1:]
				}
			}
			if len(remaining) > 0 {
				t.Errorf("missing %q in output:\n%s", remaining[0], output)
			}
		})
	}
}

// openExample opens a file from the local, gitignored inputs/ folder. A missing file skips the
// test, or fails it if AOC_REQUIRE_INPUTS=1.
func openExample(t *testing.T, name string) *os.File {
	t.Helper()
	file, err := os.Open(filepath.Join("inputs", name))
	if os.IsNotExist(err) && os.Getenv("AOC_REQUIRE_INPUTS") != "1" {
		t.Skipf("inputs/%s not found", name)
	}
	if err != nil {
		t.Fatal(err)
	}
	return file
}
