# Exec (INSERT, UPDATE, DELETE)

```go
result, err := db.Exec("INSERT INTO users (name, email) VALUES (?, ?)", name, email)
if err != nil {
    log.Fatal(err)
}

id, _ := result.LastInsertId()  // INSERT
affected, _ := result.RowsAffected()  // UPDATE/DELETE
```
