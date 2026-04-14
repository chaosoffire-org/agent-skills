# Examples

## Basic Example

```go
func ExampleAdd() {
    sum := Add(1, 2)
    fmt.Println(sum)
    // Output: 3
}
```

## Multiple Outputs

```go
func ExampleSwap() {
    a, b := "hello", "world"
    a, b = b, a
    fmt.Println(a, b)
    // Output: world hello
}
```

## Ordered Output

```go
func ExampleMulti() {
    for _, v := range []int{1, 2, 3} {
        fmt.Println(v)
    }
    // Output: 1
    // 2
    // 3
}
```
