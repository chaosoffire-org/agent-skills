# Slices

Dynamic/flexible sequences backed by arrays.

## Create Slice

```go
s := []int{1, 2, 3}          // literal
s := make([]int, 10)          // len=10, cap=10, zeroed
s := make([]int, 10, 100)     // len=10, cap=100

// Length and capacity
len(s) // number of elements
cap(s) // backing array capacity
```

## Append

May reallocate - always reassign.

```go
s = append(s, 4, 5, 6)
s = append(s, anotherSlice...)  // append slice
```

## Slicing

Shares underlying array - modifications affect both.

```go
a := []int{1, 2, 3, 4, 5}
b := a[1:3]   // [2, 3] - elements index 1,2
c := a[:3]    // [1, 2, 3] - first 3
d := a[2:]    // [3, 4, 5] - from index 2
```

## Copy

```go
copy(dst, src)  // returns count copied
copy(dst, append(dst[:0], src...)) // safe copy
```

## Remove Element

```go
s = append(s[:i], s[i+1:]...)  // remove index i
```

## 2D Slices

```go
matrix := make([][]int, rows)
for i := range matrix {
    matrix[i] = make([]int, cols)
}
```
