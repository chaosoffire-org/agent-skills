// Template: Worker Pool
// Purpose: Process jobs concurrently with bounded parallelism
// Usage: Copy and customize for parallel task processing
//
// Run: go run worker-pool.go

package main

import (
	"context"
	"fmt"
	"log"
	"sync"
	"time"
)

type Job struct {
	ID   int
	Data string
}

type Result struct {
	JobID  int
	Output string
}

func worker(ctx context.Context, id int, jobs <-chan Job, results chan<- Result, wg *sync.WaitGroup) {
	defer wg.Done()
	for job := range jobs {
		select {
		case <-ctx.Done():
			log.Printf("worker %d: cancelled", id)
			return
		default:
			// Simulate work
			time.Sleep(100 * time.Millisecond)
			results <- Result{JobID: job.ID, Output: fmt.Sprintf("processed: %s", job.Data)}
		}
	}
	log.Printf("worker %d: done", id)
}

func main() {
	ctx, cancel := context.WithTimeout(context.Background(), 5*time.Second)
	defer cancel()

	const numWorkers = 3
	const numJobs = 10

	jobs := make(chan Job, numJobs)
	results := make(chan Result, numJobs)

	var wg sync.WaitGroup

	// Start workers
	for i := 1; i <= numWorkers; i++ {
		wg.Add(1)
		go worker(ctx, i, jobs, results, &wg)
	}

	// Send jobs
	for i := 1; i <= numJobs; i++ {
		jobs <- Job{ID: i, Data: fmt.Sprintf("task-%d", i)}
	}
	close(jobs)

	// Wait for workers with context cancellation
	done := make(chan struct{})
	go func() {
		wg.Wait()
		close(done)
	}()

	select {
	case <-done:
		log.Println("all workers finished")
	case <-ctx.Done():
		log.Println("context cancelled")
	}

	// Collect results
	close(results)
	for r := range results {
		fmt.Printf("Result: job=%d output=%s\n", r.JobID, r.Output)
	}
}
