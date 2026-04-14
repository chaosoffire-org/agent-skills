# Querying

## QueryRow

Single row.

```go
var name string
var age int
err := db.QueryRow("SELECT name, age FROM users WHERE id = ?", id).Scan(&name, &age)
```

## Query

Multiple rows.

```go
rows, err := db.Query("SELECT id, name FROM users WHERE age > ?", 18)
if err != nil {
    log.Fatal(err)
}
defer rows.Close()  // always close

for rows.Next() {
    var id int
    var name string
    if err := rows.Scan(&id, &name); err != nil {
        log.Fatal(err)
    }
    fmt.Println(id, name)
}
if err := rows.Err(); err != nil {
    log.Fatal(err)
}
```

## Query with No Results

```go
_, err := db.Query("INSERT INTO users (name) VALUES (?)", name)
```
