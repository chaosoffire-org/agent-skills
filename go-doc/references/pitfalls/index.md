# Common Pitfalls

Traps and mistakes to avoid.

## Quick Reference

```go
// Nil interface trap
var i error = (*MyType)(nil)  // i is NOT nil

// Slice growth
s = append(s, element)  // MUST reassign

// Defer in loops
for i := 0; i < 5; i++ {
    defer func(n int) { fmt.Println(n) }(i)  // pass as arg
}

// Goroutine loop variable
for _, v := range values {
    v := v  // new variable in Go <1.22
    go func() { fmt.Println(v) }()
}
```

## Sections

- [Nil Interface](nil-interface.md)
- [Slice Growth](slice-growth.md)
- [Channel Deadlock](channel-deadlock.md)
- [Closing Channel](closing-channel.md)
- [Nil Channel](nil-channel.md)
- [Defer in Loops](defer-loops.md)
- [Goroutine Loop Variable](loop-variable.md)
- [Map Concurrent Access](map-concurrent.md)
- [Goroutine Leaks](goroutine-leaks.md)
- [Range Over Sliced Array](range-array.md)
- [String Iteration](string-iteration.md)
- [Mutex Value Copy](mutex-copy.md)
- [JSON Marshal](json-marshal.md)
- [Equal Structs](equal-structs.md)
