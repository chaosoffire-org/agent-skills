# Benchmarks

## Basic Benchmark

```go
func BenchmarkHello(b *testing.B) {
    for i := 0; i < b.N; i++ {
        _ = fmt.Sprintf("hello %s", "world")
    }
}

// Run with: go test -bench=.
```

## Report Allocations

```go
func BenchmarkSprintf(b *testing.B) {
    b.ReportAllocs()  // report allocations
    for i := 0; i < b.N; i++ {
        _ = fmt.Sprintf("%s %s", "hello", "world")
    }
}
```

## Compare Benchmarks

```go
func Benchmarkatoi(b *testing.B) {
    s := "42"
    for i := 0; i < b.N; i++ {
        _, _ = strconv.Atoi(s)
    }
}
```

## Benchmark Commands

```bash
go test -bench=.               # Run benchmarks
go test -bench=BenchmarkA      # Specific benchmark
go test -benchtime=5s          # Run longer
go test -count=3               # Run N times
```
