package main

import (
	"fmt"
	"math/bits"
	"os"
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
	machines := linesToMachines(lines)

	fmt.Println("Part 1:", part1(machines))
	fmt.Println("Part 2:", part2(lines))
}

type Machine struct {
	lightDiagram     int64
	buttonSchematics []int64
	joltageReqs      []int
}

func linesToMachines(lines []string) []Machine {
	var machines []Machine

	for _, line := range lines {
		m := strings.Fields(line)

		var lightSb strings.Builder
		for idx := range len(m[0]) - 2 {
			if string(m[0][idx+1]) == "#" {
				lightSb.WriteString("1")
			} else {
				lightSb.WriteString("0")
			}
		}
		lightDiagram, _ := strconv.ParseInt(lightSb.String(), 2, 64)

		buttons := m[1 : len(m)-1]
		buttonSchematics := make([]int64, len(buttons))
		for idx := range len(buttonSchematics) {
			lights := strings.Split(strings.TrimSpace(buttons[idx][1:len(buttons[idx])-1]), ",")
			lightsBinary := make([]string, len(lightSb.String()))
			for idx := range lightsBinary {
				lightsBinary[idx] = "0"
			}
			for _, l := range lights {
				light, _ := strconv.Atoi(l)
				lightsBinary[light] = "1"
			}
			var buttonSb strings.Builder
			for _, l := range lightsBinary {
				buttonSb.WriteString(l)
			}
			buttonInt, _ := strconv.ParseInt(buttonSb.String(), 2, 64)
			buttonSchematics[idx] = buttonInt
		}

		joltages := strings.Split(strings.TrimSpace(m[len(m)-1][1:len(m[len(m)-1])-1]), ",")
		joltageReqs := make([]int, len(joltages))
		for idx := range len(joltageReqs) {
			joltage, err := strconv.Atoi(joltages[idx])
			if err != nil {
				panic(err)
			}
			joltageReqs[idx] = joltage
		}

		machine := Machine{lightDiagram: lightDiagram, buttonSchematics: buttonSchematics, joltageReqs: joltageReqs}
		// fmt.Println(machine)
		machines = append(machines, machine)
	}

	return machines
}

func minButtonPresses(buttons []int64, target int64) int {
	// Gaussian elimination over GF(2)
	// We want to find which buttons to XOR to reach target

	n := len(buttons)

	// Augment each button with its index (to track which buttons we use)
	type augmented struct {
		val  int64
		mask int64 // bitmask of which original buttons compose this
	}

	rows := make([]augmented, n)
	for i, b := range buttons {
		rows[i] = augmented{val: b, mask: 1 << i}
	}

	// Row reduce
	pivot := 0
	for bit := 63; bit >= 0 && pivot < n; bit-- {
		// Find row with this bit set
		found := -1
		for i := pivot; i < n; i++ {
			if rows[i].val&(1<<bit) != 0 {
				found = i
				break
			}
		}
		if found == -1 {
			continue
		}

		// Swap to pivot position
		rows[pivot], rows[found] = rows[found], rows[pivot]

		// Eliminate this bit from all other rows
		for i := 0; i < n; i++ {
			if i != pivot && rows[i].val&(1<<bit) != 0 {
				rows[i].val ^= rows[pivot].val
				rows[i].mask ^= rows[pivot].mask
			}
		}
		pivot++
	}

	// Now find combination that produces target
	resultMask := int64(0)
	remaining := target

	for _, row := range rows {
		if row.val == 0 {
			continue
		}
		// Find highest bit in this row
		highBit := 63 - bits.LeadingZeros64(uint64(row.val))
		if remaining&(1<<highBit) != 0 {
			remaining ^= row.val
			resultMask ^= row.mask
		}
	}

	if remaining != 0 {
		return -1 // impossible
	}

	return bits.OnesCount64(uint64(resultMask))
}

func part1(machines []Machine) int {
	buttonPresses := 0

	for _, machine := range machines {
		buttonPresses += minButtonPresses(machine.buttonSchematics, machine.lightDiagram)
	}

	return buttonPresses
}

func part2(lines []string) int {
	return 0
}
