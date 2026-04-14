# Skipping Tests

## Skip in Short Mode

```go
func TestThing(t *testing.T) {
    if testing.Short() {
        t.Skip("skipping in short mode")
    }
    // ... rest of test
}
```

## Skip on Specific OS

```go
func TestOS(t *testing.T) {
    if runtime.GOOS == "windows" {
        t.Skip("skipping on Windows")
    }
}
```
