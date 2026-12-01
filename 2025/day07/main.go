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

	manifoldDiagram := createManifoldDiagram(lines)

	fmt.Println("Part 1:", part1(manifoldDiagram))
	fmt.Println("Part 2:", part2(lines))
}

func createManifoldDiagram(lines []string) [][]string {
	var diagram [][]string

	for _, line := range lines {
		var row []string
		for idx := range len(line) {
			row = append(row, string(line[idx]))
		}
		diagram = append(diagram, row)
	}

	return diagram
}

func parseManifoldDiagram(diagram [][]string) (int, [][]string) {
	splitCount := 0
	for row, line := range diagram {
		for col := range len(line) {
			item := string(line[col])
			if row < len(diagram)-1 {
				if item == "S" {
					diagram[row+1][col] = "|"
				}
				if item == "|" && row < len(diagram)-1 {
					if diagram[row+1][col] == "^" {
						if col > 0 {
							diagram[row+1][col-1] = "|"
						}
						if col < len(line)-1 {
							diagram[row+1][col+1] = "|"
						}
						splitCount++
					}
					if diagram[row+1][col] == "." {
						diagram[row+1][col] = "|"
					}
				}
			}
		}
	}

	return splitCount, diagram
}

func part1(manifoldDiagram [][]string) int {
	ans, diagram := parseManifoldDiagram(manifoldDiagram)

	for _, line := range diagram {
		fmt.Println(line)
	}

	return ans
}

func part2(lines []string) int {

	return 0
}
