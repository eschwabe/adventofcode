package main

import (
	"bufio"
	"fmt"
	"os"
	"strconv"
)

func main() {
	depths := parse()
	fmt.Fprintln(os.Stdout, "Part1")
	part1(depths)
	fmt.Fprintln(os.Stdout, "Part2")
	part2(depths)
}

func parse() []int {
	scanner := bufio.NewScanner(os.Stdin)
	depths := make([]int, 0)
	for scanner.Scan() {
		val, err := strconv.Atoi(scanner.Text())
		if err != nil {
			fmt.Fprintln(os.Stderr, "error parsing", err)
		}
		depths = append(depths, val)
	}
	if err := scanner.Err(); err != nil {
		fmt.Fprintln(os.Stderr, "reading stdin:", err)
	}
	return depths
}

func part1(depths []int) {
	prev := -1
	increase_count := 0
	for _, val := range depths {
		if prev != -1 && val > prev {
			increase_count++
		}

		prev = val
	}
	fmt.Fprintln(os.Stdout, "increase count:", increase_count)
}

func part2(depths []int) {
	prev := -1
	increase_count := 0
	for end := 3; end <= len(depths); end++ {
		sum := 0
		for _, val := range depths[end-3 : end] {
			sum += val
		}

		if prev != -1 && sum > prev {
			increase_count++
		}

		prev = sum
	}
	fmt.Fprintln(os.Stdout, "increase count:", increase_count)
}
