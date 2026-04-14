# Nil Channel

Send/receive on nil channel blocks forever.

```go
var ch chan int
<-ch  // blocks forever
ch <- 1  // blocks forever
```
