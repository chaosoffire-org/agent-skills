// Template: Database Operations
// Purpose: Common database/sql patterns with connection pooling
// Usage: Copy and customize for database access
//
// Run: go run database.go
// Note: Requires SQL driver (e.g., go get github.com/lib/pq)

package main

import (
	"context"
	"database/sql"
	"fmt"
	"log"
	"time"

	_ "github.com/lib/pq" // Import driver
)

func main() {
	// Open doesn't connect - just validates args
	db, err := sql.Open("postgres", "postgres://user:pass@localhost:5432/dbname?sslmode=disable")
	if err != nil {
		log.Fatal(err)
	}
	defer db.Close()

	// Configure pool
	db.SetMaxOpenConns(25)
	db.SetMaxIdleConns(5)
	db.SetConnMaxLifetime(5 * time.Minute)

	// Verify connection
	ctx, cancel := context.WithTimeout(context.Background(), 5*time.Second)
	defer cancel()
	if err := db.PingContext(ctx); err != nil {
		log.Fatal(err)
	}
	log.Println("Connected to database")

	// Query single row
	var name string
	err = db.QueryRowContext(ctx, "SELECT name FROM users WHERE id = $1", 1).Scan(&name)
	if err == sql.ErrNoRows {
		log.Println("user not found")
	} else if err != nil {
		log.Fatal(err)
	} else {
		fmt.Printf("User: %s\n", name)
	}

	// Query multiple rows
	rows, err := db.QueryContext(ctx, "SELECT id, name, email FROM users WHERE active = $1", true)
	if err != nil {
		log.Fatal(err)
	}
	defer rows.Close()

	for rows.Next() {
		var id int
		var name, email string
		if err := rows.Scan(&id, &name, &email); err != nil {
			log.Fatal(err)
		}
		fmt.Printf("User: id=%d name=%s email=%s\n", id, name, email)
	}
	if err := rows.Err(); err != nil {
		log.Fatal(err)
	}

	// Insert with transaction
	tx, err := db.BeginTx(ctx, nil)
	if err != nil {
		log.Fatal(err)
	}
	defer tx.Rollback()

	_, err = tx.ExecContext(ctx, "INSERT INTO users (name, email) VALUES ($1, $2)", "New User", "new@example.com")
	if err != nil {
		log.Fatal(err)
	}

	if err := tx.Commit(); err != nil {
		log.Fatal(err)
	}
	fmt.Println("User inserted successfully")
}
