# Common Patterns

## Transaction Helper

```go
func withTx(fn func(*sql.Tx) error) error {
    tx, err := db.Begin()
    if err != nil {
        return err
    }
    if err := fn(tx); err != nil {
        tx.Rollback()
        return err
    }
    return tx.Commit()
}
```

## Query Helper

```go
func queryRow(db *sql.DB, query string, args ...interface{}) (string, error) {
    var s string
    err := db.QueryRow(query, args...).Scan(&s)
    return s, err
}
```

## Create Tables

```go
_, err := db.Exec(`
    CREATE TABLE IF NOT EXISTS users (
        id SERIAL PRIMARY KEY,
        name VARCHAR(255) NOT NULL,
        email VARCHAR(255) UNIQUE,
        created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
    )
`)
```
