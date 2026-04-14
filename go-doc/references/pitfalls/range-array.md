# Range Over Sliced Array

Slicing doesn't copy - modifying original affects iteration.

```go
a := []int{1, 2, 3}
for _, v := range a[:2] {
    a = append(a, v)  // can cause infinite loop
}
```
