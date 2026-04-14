# Channel Deadlock

Sending to unbuffered channel without receiver blocks forever.

```go
ch := make(chan int)
ch <- 1  // DEADLOCK if no receiver

// Buffered channel helps
ch := make(chan int, 1)
ch <- 1  // OK (until buffer full)
```
