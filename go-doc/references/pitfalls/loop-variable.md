# Goroutine Loop Variable

Go <1.22: loop variable captured by reference.

```go
// WRONG (pre 1.22)
for _, v := range values {
    go func() {
        fmt.Println(v)  // may print wrong value
    }()
}

// CORRECT
for _, v := range values {
    v := v  // new variable
    go func() {
        fmt.Println(v)
    }()
}

// CORRECT: pass as argument
for _, v := range values {
    go func(n int) {
        fmt.Println(n)
    }(v)
}
```
