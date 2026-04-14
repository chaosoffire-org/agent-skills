# Atomic Operations

```go
import "sync/atomic"

var count int64

atomic.AddInt64(&count, 1)      // increment
atomic.LoadInt64(&count)        // read
atomic.StoreInt64(&count, 0)    // write
atomic.SwapInt64(&count, 100)   // swap and return old
```

## Available Atomic Operations

For int32, int64, uint32, uint64, uintptr, unsafe.Pointer:

- `LoadT(*T) T`
- `StoreT(*T, T)`
- `SwapT(*T, T) T`
- `AddT(*T, T) T`

For bool:

- `SwapInt32(*int32, int32) int32`
- `CompareAndSwapInt32(*int32, int32, int32) bool`
