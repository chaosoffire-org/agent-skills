# Built-in Functions

## Core Functions

```go
len(slice)    // length
cap(slice)    // capacity
append(slice, elements...)  // add elements
copy(dst, src)             // copy slices
delete(map, key)          // remove entry
make(T, size, cap)        // create slice/map/channel
new(T)                     // allocate zeroed value
```

## Complex Numbers

```go
real(complex)              // real part
imag(complex)               // imaginary part
complex(r, i)             // create complex
```

## Channel Operations

```go
close(ch)                  // close channel
```

## Panic and Recover

```go
panic(v)                   // trigger panic
recover()                  // catch panic (only in deferred function)
```

## Examples

```go
s := make([]int, 10, 100)  // len=10, cap=100
m := make(map[string]int)    // empty map
ch := make(chan int, 5)      // buffered channel

// Panic/recover pattern
func safeCall() {
    defer func() {
        if r := recover(); r != nil {
            fmt.Printf("recovered: %v\n", r)
        }
    }()
}
```
