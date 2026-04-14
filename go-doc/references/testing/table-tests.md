# Table-Driven Tests

## Pattern

```go
func TestOp(t *testing.T) {
    tests := []struct {
        name     string
        a, b     int
        op       func(int, int) int
        expected int
    }{
        {"add", 2, 3, Add, 5},
        {"sub", 5, 3, Sub, 2},
        {"mul", 3, 4, Mul, 12},
    }

    for _, tt := range tests {
        t.Run(tt.name, func(t *testing.T) {
            got := tt.op(tt.a, tt.b)
            if got != tt.expected {
                t.Errorf("%s(%d, %d) = %d; want %d",
                    tt.name, tt.a, tt.b, got, tt.expected)
            }
        })
    }
}
```
