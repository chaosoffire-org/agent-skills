# Constants and iota

## iota

Enumerated constant generator.

```go
// iota - reset at each const block, increments per line
const (
    _ = iota             // ignore first (blank identifier)
    KB ByteSize = 1 << (10 * iota)  // 1 << 10
    MB                                   // 1 << 20
    GB                                   // 1 << 30
    TB                                   // 1 << 40
)

type ByteSize float64
const (
    KB ByteSize = 1 << (10 * iota)
    MB
    GB
)

func (b ByteSize) String() string {
    switch {
    case b >= TB:
        return fmt.Sprintf("%.2fTB", b/TB)
    case b >= GB:
        return fmt.Sprintf("%.2fGB", b/GB)
    }
    return fmt.Sprintf("%.2fMB", b/MB)
}
```

## Constant Examples

```go
const (
    A = iota  // 0
    B         // 1
    C         // 2
)

const (
    D = iota + 1  // 1
    E              // 2
    F              // 3
)
```
