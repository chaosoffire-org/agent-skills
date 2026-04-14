# Goroutines

Lightweight threads managed by Go runtime.

## Start Goroutine

```go
go func() {
    // concurrent work
}()

go doSomething()  // starts immediately, doesn't wait

// Goroutines are not garbage collected until they terminate
// Use channels or context to coordinate
```

## Goroutine Characteristics

- Managed by Go runtime, not OS
- Cheap to create (stack starts at 2KB, grows dynamically)
- M:N scheduling (M goroutines on N OS threads)
- Non-blocking by default (blocked goroutine doesn't schedule others)
