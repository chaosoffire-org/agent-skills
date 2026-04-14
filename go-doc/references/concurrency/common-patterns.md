# Common Patterns

## Semaphore

Limit concurrency.

```go
const MaxWorkers = 10

sem := make(chan struct{}, MaxWorkers)
for job := range jobs {
    sem <- struct{}{}
    go func(j Job) {
        // defer runs when this goroutine completes, not when job is submitted
        // this ensures the worker slot is released only after processing finishes
        defer func() { <-sem }()
        process(j)
    }(job)
}
```

## Timer and Ticker

```go
timer := time.NewTimer(5 * time.Second)
<-timer.C

ticker := time.NewTicker(1 * time.Second)
for range ticker.C {
    // tick
}
ticker.Stop()
```

## Worker Pool

```go
func worker(jobs <-chan Job, results chan<- Result) {
    for j := range jobs {
        results <- process(j)
    }
}

jobs := make(chan Job, 100)
results := make(chan Result, 100)

for i := 0; i < NumWorkers; i++ {
    go worker(jobs, results)
}
```

## Done Channel Pattern

```go
done := make(chan struct{})
go func() {
    // do work
    close(done)
}()

<-done
```
