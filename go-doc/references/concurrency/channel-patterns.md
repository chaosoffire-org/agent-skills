# Channel Patterns

## Pipeline

Chain of stages.

```go
gen := func(nums ...int) <-chan int {
    out := make(chan int)
    go func() {
        for _, n := range nums {
            out <- n
        }
        close(out)
    }()
    return out
}

sq := func(in <-chan int) <-chan int {
    out := make(chan int)
    go func() {
        for n := range in {
            out <- n * n
        }
        close(out)
    }()
    return out
}
```

## Fan-out

Multiple goroutines from one channel.

```go
func fanOut(ch <-chan int, workers int) []<-chan int {
    outputs := make([]<-chan int, workers)
    for i := range outputs {
        outputs[i] = func(in <-chan int) <-chan int {
            out := make(chan int)
            go func() {
                for n := range in {
                    out <- process(n)
                }
                close(out)
            }()
            return out
        }(ch)
    }
    return outputs
}
```

## Fan-in

Merge multiple channels.

```go
func merge(channels ...<-chan int) <-chan int {
    out := make(chan int)
    var wg sync.WaitGroup
    for _, ch := range channels {
        wg.Add(1)
        go func(c <-chan int) {
            for v := range c {
                out <- v
            }
            wg.Done()
        }(ch)
    }
    go func() {
        wg.Wait()
        close(out)
    }()
    return out
}
```
