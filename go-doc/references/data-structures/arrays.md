# Arrays

Fixed-size, value type (copied on assignment/pass).

## Declaration

```go
// Array type includes size
var a [5]int              // 5 ints, zeroed
a := [5]int{1, 2, 3}      // partial init = {1, 2, 3, 0, 0}
a := [...]int{1, 2, 3}    // compiler counts elements
```

## Value Type

Arrays are values (not pointers).

```go
b := a    // copies entire array
a[0] = 10 // b[0] is still 1

// Pass pointer for modification
func sum(a *[3]int) int {
    total := 0
    for _, v := range *a {
        total += v
    }
    return total
}
```
