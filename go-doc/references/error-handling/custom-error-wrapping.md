# Custom Error Wrapping

Implement Unwrap for error chain traversal.

```go
type Wrapper struct {
    Op  string
    Err error
}

func (w *Wrapper) Error() string {
    return fmt.Sprintf("%s: %v", w.Op, w.Err)
}

func (w *Wrapper) Unwrap() error {
    return w.Err
}

return &Wrapper{Op: "read", Err: err}
```
