# Context Cancellation

```go
ctx, cancel := context.WithTimeout(context.Background(), 5*time.Second)
defer cancel()

row := db.QueryRowContext(ctx, "SELECT * FROM users WHERE id = ?", id)

_, err := db.ExecContext(ctx, "UPDATE users SET name = ? WHERE id = ?", name, id)
```
