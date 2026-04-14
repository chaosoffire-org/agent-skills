# SQL Injection Prevention

Always use parameterized queries.

```go
// GOOD
db.Query("SELECT * FROM users WHERE id = ?", id)

// BAD - NEVER do this
db.Query("SELECT * FROM users WHERE id = " + id)  // DANGEROUS
```
