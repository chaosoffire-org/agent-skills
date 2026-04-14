# Mutexes and Synchronization

## sync.Mutex

Mutual exclusion.

```go
var mu sync.Mutex

mu.Lock()
defer mu.Unlock()
// critical section
```

## sync.RWMutex

Multiple readers, single writer.

```go
var rwmu sync.RWMutex

rwmu.RLock()  // multiple readers OK
// read
rwmu.RUnlock()

rwmu.Lock()   // exclusive
// write
rwmu.Unlock()
```

## sync.WaitGroup

Wait for goroutines to complete.

```go
var wg sync.WaitGroup

for i := 0; i < 5; i++ {
    wg.Add(1)
    go func() {
        defer wg.Done()
        doWork()
    }()
}
wg.Wait() // blocks until all Done()
```

## sync.Once

Run code exactly once.

```go
var once sync.Once
once.Do(func() {
    init()
})
```

## sync.Cond

Condition variable.

```go
var mu sync.Mutex
cond := sync.NewCond(&mu)

mu.Lock()
for !condition {
    cond.Wait()  // blocks, unlocks mutex
}
// condition true, mutex locked
mu.Unlock()

cond.Signal()  // wake one waiter
cond.Broadcast() // wake all waiters
```
