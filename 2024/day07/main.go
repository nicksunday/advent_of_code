package main

import (
	"fmt"
	"os"
	"slices"
	"strconv"
	"strings"
)

func main() {
	inputFile := "input.txt"
	if len(os.Args) > 1 {
		inputFile = os.Args[1] + ".input.txt"
	}

	data, err := os.ReadFile(inputFile)
	if err != nil {
		panic(err)
	}
	lines := strings.Split(strings.TrimSpace(string(data)), "\n")

	fmt.Println("Part 1:", part1(lines))
	fmt.Println("Part 2:", part2(lines))
}

func parseEquation(line string) (int, []int) {
	left, right, _ := strings.Cut(line, ":")
	answer, _ := strconv.Atoi(left)
	fields := strings.Fields(right)

	equation := make([]int, len(fields))
	for i, f := range fields {
		n, _ := strconv.Atoi(f)
		equation[i] = n
	}
	return answer, equation
}

func part1(lines []string) int {
	ans := 0
	var validAnswers []int
	for _, line := range lines {
		answer, equation := parseEquation(line)
		test := answer
		slices.Reverse(equation)
		for i := 0; i < len(equation); i++ {
			if test != equation[i] && test%equation[i] == 0 {
				// fmt.Printf("%d / %d\n", test, equation[i])
				test = test / equation[i]
			} else {
				test = test - equation[i]
				// fmt.Printf("%d - %d\n", test, equation[i])
			}
		}
		if test == 0 {
			validAnswers = append(validAnswers, answer)
		}
	}
	for _, v := range validAnswers {
		ans += v
	}
	return ans
}

func part2(lines []string) int {
	return 0
}
