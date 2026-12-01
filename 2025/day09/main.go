package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"

	"github.com/paulmach/orb"
	"github.com/paulmach/orb/planar"
	"github.com/schollz/progressbar/v3"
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
	coordinates := linesToCoords(lines)

	fmt.Println("Part 1:", part1(coordinates))
	fmt.Println("Part 2:", part2(coordinates))
}

type Coordinate struct {
	x int
	y int
}

func AbsInt(x int) int {
	if x < 0 {
		return -x
	}
	return x
}

func linesToCoords(lines []string) []Coordinate {
	var coordinates []Coordinate

	for _, line := range lines {
		coords := strings.Split(strings.TrimSpace(string(line)), ",")
		x, err := strconv.Atoi(coords[0])
		if err != nil {
			panic(err)
		}
		y, err := strconv.Atoi(coords[1])
		if err != nil {
			panic(err)
		}
		coordinates = append(coordinates, Coordinate{x, y})
	}

	return coordinates
}

func createPolygon(coordinates []Coordinate) orb.Polygon {

	ring := make(orb.Ring, len(coordinates)+1)
	for i, c := range coordinates {
		ring[i] = orb.Point{float64(c.x), float64(c.y)}
	}
	ring[len(coordinates)] = orb.Point{
		float64(coordinates[0].x),
		float64(coordinates[0].y),
	}

	polygon := orb.Polygon{ring}
	return polygon
}

func polygonContainsPolygon(outer, inner orb.Polygon) bool {
	for _, point := range inner[0] {
		if !planar.PolygonContains(outer, point) {
			return false
		}
	}
	return true
}

func rectangleFullyInside(mainPolygon orb.Polygon, minX, maxX, minY, maxY int) bool {
	corners := []orb.Point{
		{float64(minX), float64(minY)},
		{float64(maxX), float64(minY)},
		{float64(maxX), float64(maxY)},
		{float64(minX), float64(maxY)},
	}

	for _, corner := range corners {
		if !planar.PolygonContains(mainPolygon, corner) {
			return false
		}
	}

	for x := minX; x <= maxX; x++ {
		if !planar.PolygonContains(mainPolygon, orb.Point{float64(x), float64(minY)}) {
			return false
		}
		if !planar.PolygonContains(mainPolygon, orb.Point{float64(x), float64(maxY)}) {
			return false
		}
	}

	for y := minY + 1; y < maxY; y++ {
		if !planar.PolygonContains(mainPolygon, orb.Point{float64(minX), float64(y)}) {
			return false
		}
		if !planar.PolygonContains(mainPolygon, orb.Point{float64(maxX), float64(y)}) {
			return false
		}
	}

	return true
}

func part1(coordinates []Coordinate) int {
	maxArea := 0

	for i, c1 := range coordinates {
		for j, c2 := range coordinates {
			if i != j {
				area := (AbsInt(c2.x-c1.x) + 1) * (AbsInt(c2.y-c1.y) + 1)
				if area > maxArea {
					maxArea = area
				}
			}
		}
	}

	return maxArea
}

func part2(coordinates []Coordinate) int {
	maxArea := 0

	mainPolygon := createPolygon(coordinates)
	mainBound := mainPolygon.Bound()

	n := len(coordinates)
	total := n * (n - 1) / 2
	bar := progressbar.Default(int64(total))

	for i, c1 := range coordinates {
		for j := i + 1; j < len(coordinates); j++ {
			// for j, c2 := range coordinates {
			c2 := coordinates[j]
			bar.Add(1)

			if c1.x == c2.x || c1.y == c2.y {
				continue
			}

			minX := min(c1.x, c2.x)
			maxX := max(c1.x, c2.x)
			minY := min(c1.y, c2.y)
			maxY := max(c1.y, c2.y)

			if float64(minX) < mainBound.Min[0] || float64(maxX) > mainBound.Max[0] ||
				float64(minY) < mainBound.Min[1] || float64(maxY) > mainBound.Max[1] {
				continue
			}
			/*
				rectangle := orb.Polygon{orb.Ring{
					{float64(minX), float64(minY)},
					{float64(maxX), float64(minY)},
					{float64(maxX), float64(maxY)},
					{float64(minX), float64(maxY)},
					{float64(minX), float64(minY)},
				}}
			*/

			// if polygonContainsPolygon(mainPolygon, rectangle) {
			if rectangleFullyInside(mainPolygon, minX, maxX, minY, maxY) {
				// area := math.Abs(planar.Area(rectangle))
				area := (AbsInt(c2.x-c1.x) + 1) * (AbsInt(c2.y-c1.y) + 1)
				// fmt.Println("Ring:", rectangle[0])
				// fmt.Println("Area:", area)
				if area > maxArea {
					maxArea = area
				}
			}
		}
	}

	return int(maxArea)
}
