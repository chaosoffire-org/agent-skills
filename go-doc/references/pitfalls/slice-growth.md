# Slice Growth

Append may reallocate - always reassign.

```go
s = append(s, element)  // MUST reassign
```

## Slice Sharing Underlying Array

```go
a := []int{1, 2, 3, 4, 5}
b := a[:2]   // b shares memory with a
b[0] = 99    // a[0] is now 99
```
