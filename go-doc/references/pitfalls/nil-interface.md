# Nil Interface

Interface holding typed nil is not nil.

```go
var p *MyType     // p is nil
var i error = p   // i is NOT nil, it holds typed nil
i != nil          // TRUE

// Fix: return explicit nil
func err() error {
    var p *MyType = nil
    if bad {
        return ErrBad
    }
    return nil  // explicit nil
}
```
