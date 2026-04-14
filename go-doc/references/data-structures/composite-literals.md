# Composite Literals

## Syntax

```go
// Struct
s := Struct{X: 1, Y: 2}

// Slice
sl := []int{1, 2, 3}

// Map
m := map[string]int{"a": 1, "b": 2}

// Array (size is part of type)
arr := [3]int{1, 2, 3}

// Pointer to composite
p := &Person{Name: "Test"}
```

## Nested Composites

```go
nested := []struct {
    X int
    Y int
}{
    {1, 2},
    {3, 4},
}
```
