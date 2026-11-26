package main

import (
	"database/sql"
	"os"

	_ "modernc.org/sqlite"
)

func openDB() *sql.DB {
	path := os.Getenv("SQLITE_PATH")
	if path == "" {
		path = "bookmarks.sqlite"
	}
	db, err := sql.Open("sqlite", path)
	if err != nil {
		panic(err)
	}
	_, err = db.Exec(`CREATE TABLE IF NOT EXISTS bookmarks (
		id INTEGER PRIMARY KEY AUTOINCREMENT,
		url TEXT NOT NULL,
		title TEXT NOT NULL,
		tags TEXT NOT NULL,
		rating INTEGER NOT NULL
	)`)
	if err != nil {
		panic(err)
	}
	return db
}
