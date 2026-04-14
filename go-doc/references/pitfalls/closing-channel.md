# Closing Channel

Only sender should close.

```go
// WRONG: panic if already closed
close(ch)
close(ch)

// WRONG: receiver closing
func consumer(ch <-chan int) {
    // ... don't close ch
}

// CORRECT: sender closes
func producer(ch chan<- int) {
    // produce
    close(ch)  // sender closes
}
```
