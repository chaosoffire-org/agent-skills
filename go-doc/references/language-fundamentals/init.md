# init() Function

Package initialization, runs before main.

```go
// init runs after imports and variable declarations
func init() {
    // Setup code
}

// Multiple init functions in same file OK
func init() {
    // runs in declaration order
}

// init with variables
var (
    home = os.Getenv("HOME")
    user = os.Getenv("USER")
)

func init() {
    if user == "" {
        log.Fatal("USER not set")
    }
}
```

## init() Characteristics

- Runs once per package (not per file)
- Runs after all imported packages are initialized
- Runs before main()
- Cannot be called explicitly
- No parameters or return values
- Multiple init functions in same package run in file order
