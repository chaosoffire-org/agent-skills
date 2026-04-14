# Batch Operations

Multiple inserts in transaction (faster than individual).

```go
tx, _ := db.Begin()
stmt, _ := tx.Prepare("INSERT INTO items (name) VALUES (?)")

for _, item := range items {
    _, err := stmt.Exec(item.Name)
    if err != nil {
        tx.Rollback()
        return err
    }
}
return tx.Commit()
```
