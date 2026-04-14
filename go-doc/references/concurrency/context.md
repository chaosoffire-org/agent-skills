# Context

Cancellation, deadline, timeout, and request-scoped values.

## Create Contexts

```go
ctx, cancel := context.Background()
ctx, cancel := context.WithCancel(parent)
ctx, cancel := context.WithTimeout(parent, 5*time.Second)
ctx, cancel := context.WithDeadline(parent, time.Date)

// Cancel release resources
defer cancel()
```

## Request-scoped Values

No cancellation propagation.

```go
ctx = context.WithValue(ctx, "userID", userID)
userID := ctx.Value("userID")  // retrieve value
```

## Check for Cancellation

```go
select {
case <-ctx.Done():
    return ctx.Err()
default:
    // continue
}
```

## Context.Err() Return Values

- `context.Canceled`: explicitly canceled
- `context.DeadlineExceeded`: deadline passed
- `context.Err()` returns the specific error

## Pass to Functions

```go
doSomething(ctx context.Context) error {
    timer := time.NewTimer(1 * time.Second)
    defer timer.Stop()
    select {
    case <-timer.C:
        return nil
    case <-ctx.Done():
        return ctx.Err()
    }
}
```
