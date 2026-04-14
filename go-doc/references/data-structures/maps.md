# Maps

Key-value hash tables.

## Create Map

```go
m := make(map[string]int)           // empty
m := map[string]int{"one": 1}       // with data
```

## Operations

```go
m["key"] = value      // set
val := m["key"]       // get (zero value if missing)
val, ok := m["key"]   // comma ok idiom (check existence)
delete(m, "key")      // delete (safe if key missing)

// Check existence
if val, ok := m["key"]; ok {
    fmt.Println(val)
}
```

## Iteration

Order is random.

```go
for k, v := range m {
    fmt.Println(k, v)
}

// Only keys or values
for k := range m { }
for _, v := range m { }

// Delete during iteration is safe
for k, v := range m {
    if v < 0 {
        delete(m, k)
    }
}
```

## Nil Map

Safe to read, unsafe to write.

```go
var m map[string]int
_ = m["none"]  // returns 0, no panic
// m["key"] = 1  // PANICS
```

## Merge Maps

```go
for k, v := range src {
    dst[k] = v
}
```
