# Map Concurrent Access

Concurrent write to map panics.

```go
m := make(map[string]int)

// WRONG: race condition
go func() { m["a"] = 1 }()
go func() { m["b"] = 2 }()

// CORRECT: use sync.Mutex or sync.RWMutex
var mu sync.Mutex
mu.Lock()
m["a"] = 1
mu.Unlock()

// Or use sync.Map for simple cases
var sm sync.Map
sm.Store("a", 1)
```
