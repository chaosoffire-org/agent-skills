# Channels

Typed conduits for communication between goroutines.

## Create Channel

```go
ch := make(chan int)           // unbuffered
ch := make(chan int, 100)      // buffered with capacity
```

## Send and Receive

```go
// Send (blocks until receiver ready for unbuffered)
ch <- value

// Receive (blocks until sender ready for unbuffered)
val := <-ch
```

## Close

Sender only - receiver gets zero value after close.

```go
close(ch)

// Receive with comma ok (check if closed)
val, ok := <-ch  // ok=false when closed
```

## Range over Channel

Drains until closed.

```go
for v := range ch {
    fmt.Println(v)
}
```

## Select

Non-blocking multi-way coordination.

```go
select {
case msg := <-ch1:
    fmt.Println(msg)
case val := <-ch2:
    fmt.Println(val)
case ch3 <- data:
    fmt.Println("sent")
default:
    fmt.Println("no ready channel")
}
```

## Directional Channels

Restriction for function parameters.

```go
func producer(ch chan<- int) {  // send-only
    ch <- 42
}

func consumer(ch <-chan int) {  // receive-only
    val := <-ch
}
```
