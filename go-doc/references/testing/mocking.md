# Mocking

## Interface for Dependency

```go
type DB interface {
    Get(id string) (string, error)
}

// Real implementation
type RealDB struct{}

func (RealDB) Get(id string) (string, error) {
    // actual implementation
}

// Mock for testing
type MockDB struct {
    Data map[string]string
}

func (m MockDB) Get(id string) (string, error) {
    v, ok := m.Data[id]
    if !ok {
        return "", ErrNotFound
    }
    return v, nil
}

func TestGet(t *testing.T) {
    db := MockDB{Data: map[string]string{"1": "test"}}
    got, err := Get(db, "1")
    // ... assertions
}
```
