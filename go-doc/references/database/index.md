# Database Access

database/sql patterns, transactions, prepared statements.

## Quick Reference

```go
db, err := sql.Open("postgres", "url")
db.SetMaxOpenConns(25)
db.SetMaxIdleConns(5)

row := db.QueryRow("SELECT * FROM users WHERE id = ?", id)

tx, _ := db.Begin()
tx.Exec("UPDATE ...")
tx.Commit()
```

## Sections

- [database/sql](database-sql.md)
- [Querying](querying.md)
- [Exec](exec.md)
- [Transactions](transactions.md)
- [Prepared Statements](prepared-statements.md)
- [NULL Handling](null-handling.md)
- [Context Cancellation](context-cancellation.md)
- [Batch Operations](batch-operations.md)
- [Common Patterns](common-patterns.md)
- [SQL Injection Prevention](injection.md)
