# Equal Structs

Structs with different field order are not equal.

```go
type A struct{ X, Y int }
type B struct{ Y, X int }

a := A{X: 1, Y: 2}
b := B{X: 1, Y: 2}

// a != b (different types)
// reflect.DeepEqual(a, B{X:1,Y:2}) == true
```
