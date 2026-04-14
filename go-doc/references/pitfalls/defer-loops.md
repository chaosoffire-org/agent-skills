# Defer in Loops

Defer executes at function end, not loop iteration.

```go
for i := 0; i < 5; i++ {
    defer fmt.Println(i)  // prints 4,3,2,1,0 (LIFO)
}

// Correct: wrap in closure
for i := 0; i < 5; i++ {
    defer func(n int) {
        fmt.Println(n)
    }(i)
}
```
