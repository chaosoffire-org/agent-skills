# Interfaces

Polymorphism through method sets.

## Interface Definition

```go
type Writer interface {
    Write([]byte) (int, error)
}

// Implicit implementation (no implements keyword)
type MyWriter struct{}

func (w MyWriter) Write(data []byte) (int, error) {
    return len(data), nil
}
```

## Empty Interface

Accepts anything.

```go
var v interface{} = 10
var v interface{} = "string"
var v interface{} = []int{1, 2}
```

## Type Assertion

Panics if wrong type (use comma ok idiom to be safe).

```go
var w Writer = MyWriter{}
s := w.(string)      // PANICS
s := w.(MyWriter)    // OK, type conversion

// Comma ok idiom
s, ok := w.(string)  // ok=false, s=zero
if s, ok := w.(MyWriter); ok {
    fmt.Println("is MyWriter")
}
```

## Type Switch

```go
switch v := w.(type) {
case MyWriter:
    // v is MyWriter
case nil:
    // v is nil interface
default:
    // v is something else
}
```
