# Data Structures

Slices, maps, arrays, structs, interfaces, and type conversions.

## Quick Reference

```go
// Slice (dynamic array)
s := []int{1, 2, 3}
s = append(s, 4)

// Map (hash table)
m := make(map[string]int)
m["key"] = value

// Array (fixed size)
var a [5]int

// Struct
type Person struct {
    Name string
    Age  int
}

// Interface
type Reader interface {
    Read([]byte) (int, error)
}
```

## Sections

- [Slices](slices.md)
- [Maps](maps.md)
- [Arrays](arrays.md)
- [Structs](structs.md)
- [Interfaces](interfaces.md)
- [Type Conversion](type-conversion.md)
- [Composite Literals](composite-literals.md)
