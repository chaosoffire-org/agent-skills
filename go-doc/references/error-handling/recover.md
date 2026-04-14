# Recover

Only for exceptional circumstances - panics are for programming errors, not runtime errors.

## Recover from Panic

Only in deferred function.

```go
func safeCall() {
    defer func() {
        if r := recover(); r != nil {
            fmt.Printf("recovered: %v\n", r)
        }
    }()
    // ... may panic
}
```

## Convert Panic to Error

Common pattern.

```go
func do()(err error){
    defer func() {
        if r := recover(); r != nil {
            err = fmt.Errorf("panic: %v", r)
        }
    }()
    // ... may panic
    return nil
}
```
