# Error Return Style

## Return Immediately

Caller decides how to handle.

```go
func do() error {
    if err := step1(); err != nil {
        return err
    }
    return step2()
}
```

## Handle and Continue

```go
func do() error {
    if err := risky(); err != nil {
        log.Printf("warning: %v", err)
        // continue with default
    }
    return safe()
}
```

## Log and Return

```go
if err != nil {
    return fmt.Errorf("doing X: %w", err)
}
```
