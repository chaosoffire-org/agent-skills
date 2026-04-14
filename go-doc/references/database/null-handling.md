# NULL Handling

## sql.Null* Types

```go
var name sql.NullString
var age sql.NullInt64

row.Scan(&name, &age)
if name.Valid {
    fmt.Println(name.String)
}
```

## Pointer Types (Go 1.22+)

```go
var name *string
row.Scan(&name)
if name != nil {
    fmt.Println(*name)
}
```
