# Goroutine Leaks

Goroutines never exit if channels never close.

```go
import "fmt"

// WRONG: goroutine blocks forever
func main() {
    ch := make(chan int)
    go func() {
        result := <-ch  // blocks forever
        fmt.Println(result)
    }()
    // ch never closed, goroutine leaks
}

// CORRECT: close or use context
func main() {
    ch := make(chan int, 1)
    ch <- result
    close(ch)  // or use context for cancellation
}
```
