# HTTP Error Handling

## http.Handler

```go
func handler(w http.ResponseWriter, r *http.Request) {
    if err := doSomething(); err != nil {
        http.Error(w, err.Error(), 500)
        return
    }
}
```

## API Response

```go
type ErrorResponse struct {
    Error string `json:"error"`
}

func handleError(w http.ResponseWriter, err error) {
    w.Header().Set("Content-Type", "application/json")
    w.WriteHeader(http.StatusInternalServerError)
    json.NewEncoder(w).Encode(ErrorResponse{Error: err.Error()})
}
```
