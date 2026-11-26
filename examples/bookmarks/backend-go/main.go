package main

import (
	"net/http"
	"os"

	"bookmarks/handlers"
)

func main() {
	server := &handlers.Server{DB: openDB()}
	mux := http.NewServeMux()
	mux.HandleFunc("GET /api/bookmarks", server.List)
	mux.HandleFunc("POST /api/bookmarks", server.Create)

	port := os.Getenv("PORT")
	if port == "" {
		port = "3104"
	}
	_ = http.ListenAndServe("127.0.0.1:"+port, mux)
}
