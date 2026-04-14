# Checking Errors

## Always Check Errors

```go
if err != nil {
    return err
}
```

## Identity Check

For sentinel errors.

```go
if errors.Is(err, os.ErrNotExist) { }
```

## Type Assertion

For custom errors.

```go
var myErr *MyError
if errors.As(err, &myErr) {
    fmt.Println(myErr.Code)
}
```

## Multiple Error Types

```go
switch {
case errors.Is(err, os.ErrNotExist):
    // handle not found
case errors.Is(err, os.ErrPermission):
    // handle permission
default:
    // handle other
}
```
