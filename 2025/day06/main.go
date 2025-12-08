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
	operators, numbers := composeHomework(lines)

	lines2 := strings.Split(string(data), "\n")

	fmt.Println("Part 1:", part1(operators, numbers))
	fmt.Println("Part 2:", part2(lines2))
}

func composeHomework(lines []string) ([]string, [][]int) {
	operators := strings.Fields(lines[len(lines)-1])
	numbers := make([][]int, len(lines)-1)
	for idx, line := range lines[:len(lines)-1] {
		stringNumbers := strings.Fields(line)
		intNumbers := make([]int, 0, len(stringNumbers))
		for _, n := range stringNumbers {
			number, err := strconv.Atoi(n)
			if err != nil {
				panic(err)
			}
			intNumbers = append(intNumbers, number)
		}
		numbers[idx] = intNumbers
	}
	return operators, numbers
}

func apply(a int, op string, b int) int {
	switch op {
	case "+":
		return a + b
	case "*":
		return a * b
	}
	panic("unknown operator")
}

func part1(operators []string, numbers [][]int) int {
	numCols := len(operators)
	ans := 0

	for col := 0; col < numCols; col++ {
		result := numbers[0][col]
		for row := 1; row < len(numbers); row++ {
			result = apply(result, operators[col], numbers[row][col])
		}
		ans += result
	}
	return ans
}

func part2(lines []string) int {
	ans := 0

	column := len(lines[0]) - 1

	var numbers []string
	for column >= 0 {
		var sb strings.Builder
		var character string
		for idx := range len(lines) - 1 {
			character = string(lines[idx][column])
			if !slices.Contains([]string{"+", "*", " "}, character) {
				sb.WriteString(character)
			}
		}
		numStr := sb.String()
		if numStr != "" {
			numbers = append(numbers, sb.String())
		}
		op := string(lines[len(lines)-1][column])
		column--
		if op == "+" || op == "*" {
			result, err := strconv.Atoi(numbers[0])
			if err != nil {
				panic(err)
			}
			for _, n := range numbers[1:] {
				number, err := strconv.Atoi(n)
				if err != nil {
					panic(err)
				}
				result = apply(result, op, number)
			}
			ans += result
			numbers = nil
		}
	}

	return ans
}
