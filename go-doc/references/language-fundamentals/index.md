# Language Fundamentals

Core syntax, types, control flow, functions, and generics.

## Quick Reference

```go
// Variables
var x int = 10
x := 10                    // short declaration
const Pi = 3.14159        // constant

// Control flow
if x > 0 { }              // no parentheses
for i := 0; i < 10; i++ { }
switch x { case 1: }

// Functions
func divide(a, b float64) (float64, error) { }

// Methods
func (p *Person) Name() string { }

// Generics (Go 1.18+)
func Min[T comparable](a, b T) T { }
type Stack[T any] struct { items []T }
```

## Sections

- [Variables & Types](variables-types.md)
- [Control Flow](control-flow.md)
- [Functions & Methods](functions.md)
- [Generics](generics.md)
- [Constants & iota](constants-iota.md)
- [init() Function](init.md)
- [Naming Conventions](naming.md)
- [Built-in Functions](built-in-functions.md)
