// Template: Pipeline with Fan-Out
// Purpose: Process data through stages with parallel workers
// Usage: Copy and customize for data processing pipelines
//
// Run: go run pipeline.go

package main

import (
	"fmt"
	"sync"
)

func generate(nums ...int) <-chan int {
	out := make(chan int)
	go func() {
		for _, n := range nums {
			out <- n
		}
		close(out)
	}()
	return out
}

func square(in <-chan int) <-chan int {
	out := make(chan int)
	go func() {
		for n := range in {
			out <- n * n
		}
		close(out)
	}()
	return out
}

func filter(in <-chan int, threshold int) <-chan int {
	out := make(chan int)
	go func() {
		for n := range in {
			if n >= threshold {
				out <- n
			}
		}
		close(out)
	}()
	return out
}

func merge(chans ...<-chan int) <-chan int {
	out := make(chan int)
	var wg sync.WaitGroup
	wg.Add(len(chans))

	for _, ch := range chans {
		go func(c <-chan int) {
			defer wg.Done()
			for n := range c {
				out <- n
			}
		}(ch)
	}

	go func() {
		wg.Wait()
		close(out)
	}()

	return out
}

func main() {
	// Pipeline: generate -> square -> filter
	nums := generate(1, 2, 3, 4, 5, 6, 7, 8, 9, 10)
	squared := square(nums)
	filtered := filter(squared, 25)

	// Drain pipeline
	for n := range filtered {
		fmt.Printf("Result: %d\n", n)
	}

	// Fan-out: same input to multiple processors
	dual := merge(square(generate(1, 2, 3)), square(generate(4, 5, 6)))
	fmt.Println("\nFan-out results:")
	for n := range dual {
		fmt.Printf("  %d\n", n)
	}
}
