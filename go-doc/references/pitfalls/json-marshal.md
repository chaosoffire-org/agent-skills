# JSON Marshal with Private Fields

Only exported fields are marshaled.

```go
type User struct {
    ID    int    `json:"id"`
    name  string `json:"name"`  // NOT marshaled
    Password string `json:"-"`  // Ignored
}
```
