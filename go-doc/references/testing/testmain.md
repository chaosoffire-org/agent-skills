# TestMain

Setup and teardown for all tests.

```go
func TestMain(m *testing.M) {
    // Setup (run once)
    flag.Parse()
    os.Setenv("ENV", "test")
    code := m.Run()  // runs all tests
    // Teardown
    os.Exit(code)
}
```
