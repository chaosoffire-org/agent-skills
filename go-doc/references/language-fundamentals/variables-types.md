# Variables and Types

## Variable Declaration

```go
// Variable declaration
var x int = 10
x := 10                    // Short declaration (function scope)
var y = 20                 // Type inference
var a, b = 10, "hello"    // Multiple declaration

// Constants (compile-time only)
const Pi = 3.14159
const (
    KB = 1 << 10
    MB = 1 << 20
    GB = 1 << 30
)
```

## Basic Types

```go
bool
string
int, int8, int16, int32, int64
uint, uint8, uint16, uint32, uint64
float32, float64
complex64, complex128
byte    // alias for uint8
rune    // alias for int32 (Unicode code point)
```

## Zero Values

Important: zero value is always valid.

```go
var i int     // 0
var s string  // ""
var b bool    // false
var p *int    // nil
var m map[string]int  // nil (not safe to write)
var sl []int          // nil
```
