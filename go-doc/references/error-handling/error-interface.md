# Error Interface

```go
type error interface {
    Error() string
}
```

## Creating Errors

```go
err := errors.New("something failed")
err := fmt.Errorf("operation failed: %s", details)
```

## Sentinel Errors

Predefined errors for common conditions.

```go
var ErrNotFound = errors.New("not found")
var ErrPermission = errors.New("permission denied")
```

## Custom Error Type

```go
type MyError struct {
    Msg string
    Code int
}

func (e *MyError) Error() string {
    return fmt.Sprintf("%s (code: %d)", e.Msg, e.Code)
}
```
