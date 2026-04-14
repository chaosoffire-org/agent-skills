# Mutex Value Copy

Copying struct with mutex copies unlocked mutex.

```go
type Counter struct {
    mu  sync.Mutex
    n   int
}

c := Counter{}
c2 := c    // WRONG: copies mutex state
c2.mu.Lock()  // This doesn't protect c.n

// CORRECT: use pointer
type Counter struct {
    mu  sync.Mutex
    n   int
}
c := &Counter{}
```
