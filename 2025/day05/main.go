package main

import (
	"fmt"
	"os"
	"slices"
	"sort"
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
	database := strings.Split(strings.TrimSpace(string(data)), "\n\n")
	ingredientRanges := strings.Split(database[0], "\n")
	availableIngredients := strings.Split(database[1], "\n")

	fmt.Println("Part 1:", part1(ingredientRanges, availableIngredients))
	fmt.Println("Part 2:", part2(ingredientRanges))
}

type Range struct {
	Min int
	Max int
}

func generateFreshRange(ingredientRanges []string) []Range {
	var freshIDs []Range

	for _, r := range ingredientRanges {
		s, e, _ := strings.Cut(r, "-")
		start, err := strconv.Atoi(s)
		if err != nil {
			panic(err)
		}
		end, err := strconv.Atoi(e)
		if err != nil {
			panic(err)
		}
		freshRange := Range{start, end}
		freshIDs = append(freshIDs, freshRange)
	}

	sort.Slice(freshIDs, func(i, j int) bool {
		return freshIDs[i].Min < freshIDs[j].Min
	})

	merged := []Range{freshIDs[0]}

	for _, r := range freshIDs[1:] {
		last := &merged[len(merged)-1]
		if r.Min <= last.Max+1 {
			if r.Max > last.Max {
				last.Max = r.Max
			}
		} else {
			merged = append(merged, r)
		}
	}

	return merged
}

func ingredientInts(availableIngredients []string) []int {
	ingredients := make([]int, len(availableIngredients))
	for idx, ing := range availableIngredients {
		ingredient, err := strconv.Atoi(ing)
		if err != nil {
			panic(err)
		}
		ingredients[idx] = ingredient
	}
	slices.Sort(ingredients)
	return ingredients
}

func part1(ingredientRanges []string, availableIngredients []string) int {
	freshCount := 0

	freshIDs := generateFreshRange(ingredientRanges)
	ingredients := ingredientInts(availableIngredients)

	for _, ingredient := range ingredients {
		idx := sort.Search(len(freshIDs), func(i int) bool {
			return freshIDs[i].Max >= ingredient
		})

		if idx < len(freshIDs) && ingredient >= freshIDs[idx].Min && ingredient <= freshIDs[idx].Max {
			freshCount++
		}
	}

	return freshCount
}

func part2(ingredientRanges []string) int {
	total := 0

	freshIDs := generateFreshRange(ingredientRanges)

	for _, freshRange := range freshIDs {
		total += freshRange.Max - freshRange.Min + 1
	}

	return total
}
