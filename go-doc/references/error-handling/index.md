# Error Handling

Go uses errors as values - no exceptions.

## Quick Reference

```go
// Create errors
err := errors.New("something failed")
err := fmt.Errorf("operation failed: %s", details)

// Check errors
if err != nil { return err }
errors.Is(err, os.ErrNotExist)
errors.As(err, &myErr)

// Wrap errors
return fmt.Errorf("fetch user: %w", err)
```

## Sections

- [Error Interface](error-interface.md)
- [Checking Errors](checking-errors.md)
- [Wrapping Errors](wrapping-errors.md)
- [Error Return Style](error-return-style.md)
- [Recover](recover.md)
- [Custom Error Wrapping](custom-error-wrapping.md)
- [HTTP Errors](http-errors.md)
