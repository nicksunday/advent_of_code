package main

import (
	"fmt"
	"os"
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
	nodeMap := buildNodeMap(lines)

	fmt.Println("Part 1:", part1(nodeMap))
	fmt.Println("Part 2:", part2(lines))
}

func buildNodeMap(lines []string) map[string][]string {
	m := make(map[string][]string)

	for _, line := range lines {
		raw := strings.Split(strings.TrimSpace(line), ":")
		device := raw[0]
		output := strings.Fields(raw[1])
		m[device] = append(m[device], output...)
	}

	fmt.Println(m)
	return m
}

func dfs(start string, nodeGraph map[string][]string) {
	stack := []string{start}

	for len(stack) > 0 {
		node := stack[len(stack)-1]
		stack = stack[:len(stack)-1]

		for _, neighbor := range nodeGraph[node] {
			stack = append(stack, neighbor)
		}
	}
}

func part1(nodeMap map[string][]string) int {
	return 0
}

func part2(lines []string) int {
	return 0
}
