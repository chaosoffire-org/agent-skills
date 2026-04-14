# Test Files

## Naming

Files named `*_test.go` in same package or `package_test` for external tests.

```go
package main  // or package main_test for external tests

import (
    "testing"
)

// Test function naming: TestXxx (Xxx is capitalized)
func TestAdd(t *testing.T) {
    result := Add(2, 3)
    if result != 5 {
        t.Errorf("Add(2, 3) = %d; want 5", result)
    }
}
```

## Subtests

```go
func TestSplit(t *testing.T) {
    tests := []struct {
        input    string
        sep      string
        expected []string
    }{
        {"a,b,c", ",", []string{"a", "b", "c"}},
        {"a b c", " ", []string{"a", "b", "c"}},
    }

    for _, tt := range tests {
        t.Run(tt.input, func(t *testing.T) {
            got := Split(tt.input, tt.sep)
            if !equal(got, tt.expected) {
                t.Errorf("Split(%q, %q) = %v; want %v",
                    tt.input, tt.sep, got, tt.expected)
            }
        })
    }
}
```
