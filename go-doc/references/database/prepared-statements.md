# Prepared Statements

Prepare once, use many times.

```go
stmt, err := db.Prepare("SELECT * FROM users WHERE id = ?")
if err != nil {
    log.Fatal(err)
}
defer stmt.Close()

var name string
err = stmt.QueryRow(1).Scan(&name)
err = stmt.QueryRow(2).Scan(&name)

// In transactions
tx, _ := db.Begin()
stmt, _ := tx.Prepare("INSERT INTO logs (msg) VALUES (?)")
defer stmt.Close()
stmt.Exec("message1")
stmt.Exec("message2")
tx.Commit()
```
