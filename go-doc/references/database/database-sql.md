# database/sql

```go
import "database/sql"

var db *sql.DB  // global handle

// Open (doesn't connect, just creates handle)
db, err := sql.Open("postgres", "postgres://user:pass@localhost/db?sslmode=disable")
db, err := sql.Open("mysql", "user:pass@tcp(localhost:3306)/dbname")

// Configure connection pool
db.SetMaxOpenConns(25)
db.SetMaxIdleConns(5)
db.SetConnMaxLifetime(5 * time.Minute)

// Close when done
defer db.Close()

// Ping to verify connection
if err := db.Ping(); err != nil {
    log.Fatal(err)
}
```
