# Type Conversion

Explicit conversion required (no implicit widening).

```go
i := 42
f := float64(i)  // int to float64
b := byte(i)     // int to byte
```

## String Conversions

```go
// String to byte slice and back
bs := []byte("hello")
s := string(bs)

// Go 1.15+: integers to strings
s := string(rune('A'))       // "A"
s := string(rune(0x1F600))   // 😀
```

## String Builder

Avoid allocation when building strings.

```go
// Buffer to string (avoids allocation)
b := []byte{'h', 'i'}
s := string(b)  // allocates

// Better for large buffers
sb := strings.Builder{}
sb.Write([]byte("hello"))
s := sb.String()
```
