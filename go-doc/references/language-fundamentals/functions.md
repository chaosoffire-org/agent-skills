# Functions and Methods

## Multiple Return Values

Idiomatic Go pattern for error handling.

```go
func divide(a, b float64) (float64, error) {
    if b == 0 {
        return 0, errors.New("division by zero")
    }
    return a / b, nil
}

// Named return values (useful for documentation)
func split(sum int) (x, y int) {
    x = sum * 4 / 9
    y = sum - x
    return // naked return (clearer with named returns)
}
```

## Variadic Functions

```go
func sum(nums ...int) int {
    total := 0
    for _, n := range nums {
        total += n
    }
    return total
}
sum(1, 2, 3) // 6
```

## Functions as Values

```go
fn := func(x int) int { return x * 2 }
fn(5) // 10
```

## Defer

Runs at end of enclosing function, LIFO order.

```go
func read() error {
    f, err := os.Open("file")
    if err != nil {
        return err
    }
    defer f.Close()  // guaranteed to run even on panic
    defer log.Println("closing") // runs before f.Close
    // ... use f
    return nil
}

// Deferred function arguments evaluated at defer site
func demo() {
    x := 1
    defer fmt.Println("x =", x) // prints "x = 1" not "x = 2"
    x = 2
}
```

## Pointers

```go
// & gets address, * dereferences
x := 10
p := &x
*p = 20  // x is now 20

// Pointer types
var ip *int  // nil pointer
p := new(int)  // allocated, zeroed

// No pointer arithmetic in Go (safety)
```

## Method Receivers

```go
type Counter int

func (c *Counter) Increment() {  // pointer receiver (can modify)
    *c++
}

func (c Counter) Value() int {    // value receiver (copy)
    return int(c)
}

// Method sets
// T method set includes T and *T
// *T method set includes only *T
```
