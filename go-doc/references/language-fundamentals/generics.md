# Generics (Go 1.18+)

Type parameters for functions and types.

## Generic Functions

```go
func Min[T comparable](a, b T) T {
    if a < b {
        return a
    }
    return b
}
Min(1, 2)           // type inferred as int
Min("a", "b")       // type inferred as string
```

## Generic Types

```go
type Stack[T any] struct {
    items []T
}

func (s *Stack[T]) Push(item T) {
    s.items = append(s.items, item)
}

func (s *Stack[T]) Pop() T {
    item := s.items[len(s.items)-1]
    s.items = s.items[:len(s.items)-1]
    return item
}
```

## Type Constraints

```go
type Ordered interface {
    ~int | ~float64 | ~string
}

func Max[T Ordered](a, b T) T {
    if a > b {
        return a
    }
    return b
}
```

## Predefined Constraints (Go 1.21+)

The `cmp` package provides standard constraints for modern Go:

```go
import "cmp"

func Sum[T cmp.Ordered](values []T) T { ... }
func Min[T cmp.Ordered](a, b T) T { ... }
```

## Generic Slice Functions

```go
func Contains[T comparable](slice []T, item T) bool {
    for _, v := range slice {
        if v == item {
            return true
        }
    }
    return false
}

func IndexOf[T comparable](slice []T, item T) int {
    for i, v := range slice {
        if v == item {
            return i
        }
    }
    return -1
}

func Filter[T any](slice []T, predicate func(T) bool) []T {
    result := make([]T, 0)
    for _, v := range slice {
        if predicate(v) {
            result = append(result, v)
        }
    }
    return result
}

func Map[T, U any](slice []T, transform func(T) U) []U {
    result := make([]U, len(slice))
    for i, v := range slice {
        result[i] = transform(v)
    }
    return result
}
```
