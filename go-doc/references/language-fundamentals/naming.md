# Naming Conventions

## Getters

NO Get prefix.

```go
type Person struct {
    name string  // unexported
}

func (p *Person) Name() string {  // NOT GetName()
    return p.name
}
```

## Interface Naming

-er suffix for single method interfaces.

```go
type Reader interface {
    Read(p []byte) (n int, err error)
}
type Writer interface {
    Write(p []byte) (n int, err error)
}
type ReadWriter interface {
    Reader
    Writer
}
```

## Package Naming

- Short, lowercase
- No underscores
- Usually one word

```go
import "bytes"    // NOT import "Bytes_Buffer"
import "fmt"      // NOT import "formatting"
import "strings"  // NOT import "string_helper"
```

## Error Messages

No capital letters, no punctuation at end.

```go
errors.New("something failed")  // NOT "Something Failed."
errors.New("invalid input")     // NOT "Invalid Input"
errors.New("user not found")    // NOT "User Not Found."
```

## MixedCase for Exported Names

Use PascalCase for exported (public) identifiers.

```go
type HTTPRequest struct { }
func ParseJSON() { }
const MaxBufferSize = 4096
```
