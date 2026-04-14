# Concurrency

Go's concurrency model based on CSP (Communicating Sequential Processes).

## Quick Reference

```go
// Goroutine
go func() {
    // concurrent work
}()

// Channel
ch := make(chan int)           // unbuffered
ch := make(chan int, 100)      // buffered

// Select
select {
case msg := <-ch1:
    fmt.Println(msg)
case ch3 <- data:
    fmt.Println("sent")
default:
    fmt.Println("no ready channel")
}

// WaitGroup
var wg sync.WaitGroup
wg.Add(1)
go func() { defer wg.Done(); doWork() }()
wg.Wait()
```

## Sections

- [Goroutines](goroutines.md)
- [Channels](channels.md)
- [Channel Patterns](channel-patterns.md)
- [Mutexes](mutexes.md)
- [Context](context.md)
- [Atomic Operations](atomic.md)
- [Common Patterns](common-patterns.md)
- [Race Detector](race-detector.md)
