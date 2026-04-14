# Wrapping Errors

## Wrap with fmt.Errorf

```go
return fmt.Errorf("fetch user: %w", err)

// unwrap is automatic with %w
if errors.Is(err, os.ErrNotExist) {
    // works even if wrapped
}
```

## Wrap with Additional Context

```go
return fmt.Errorf("process %s: %w", name, err)
```
