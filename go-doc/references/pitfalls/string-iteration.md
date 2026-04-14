# String Iteration

Range iterates over runes, not bytes.

```go
s := "Hello世界"
for i, r := range s {
    fmt.Printf("%d: %c\n", i, r)  // i is byte index, jumps
}

// For byte index:
for i := 0; i < len(s); i++ {
    fmt.Printf("%d: %c\n", i, s[i])
}
```
