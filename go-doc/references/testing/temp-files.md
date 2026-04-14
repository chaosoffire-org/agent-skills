# Temporary Files

```go
func TestWrite(t *testing.T) {
    tmp, err := os.CreateTemp("", "test*.txt")
    if err != nil {
        t.Fatal(err)
    }
    defer os.Remove(tmp.Name())
    tmp.WriteString("hello")
    // ... test
}
```
