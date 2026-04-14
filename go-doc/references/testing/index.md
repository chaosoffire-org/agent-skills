# Testing

Test files, table-driven tests, benchmarks, and HTTP testing.

## Quick Reference

```go
func TestAdd(t *testing.T) {
    result := Add(2, 3)
    if result != 5 {
        t.Errorf("Add(2, 3) = %d; want 5", result)
    }
}

func TestMain(m *testing.M) {
    // setup
    code := m.Run()
    // teardown
    os.Exit(code)
}
```

## Sections

- [Test Files](test-files.md)
- [Assertion Helpers](assertion-helpers.md)
- [TestMain](testmain.md)
- [Benchmarks](benchmarks.md)
- [Examples](examples.md)
- [Table-Driven Tests](table-tests.md)
- [Skipping Tests](skipping.md)
- [Temporary Files](temp-files.md)
- [Mocking](mocking.md)
- [HTTP Testing](http-testing.md)
