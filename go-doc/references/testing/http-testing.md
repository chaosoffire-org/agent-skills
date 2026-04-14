# HTTP Testing

## httptest.NewRecorder

```go
func TestHandler(t *testing.T) {
    req := httptest.NewRequest("GET", "/hello", nil)
    w := httptest.NewRecorder()

    handler(w, req)

    if w.Code != http.StatusOK {
        t.Errorf("status = %d; want %d", w.Code, http.StatusOK)
    }
    if w.Body.String() != "hello" {
        t.Errorf("body = %q; want %q", w.Body.String(), "hello")
    }
}
```
