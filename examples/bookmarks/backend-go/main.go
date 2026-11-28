package main

import (
	"net/http"
	"os"

	"bookmarks/handlers"
	contract "bookmarks/internal/bookmarks_contract"
)

func main() {
	server := &handlers.Server{DB: openDB()}

	mux := http.NewServeMux()
	mux.HandleFunc(contract.RouteOf(contract.EndpointListBookmarks).Pattern, server.List)
	mux.HandleFunc(contract.RouteOf(contract.EndpointCreateBookmark).Pattern, server.Create)

	mux.HandleFunc("GET /openapi.json", func(w http.ResponseWriter, _ *http.Request) {
		spec, err := contract.ContractOpenapiJsonHost()
		if err != nil {
			http.Error(w, err.Error(), http.StatusInternalServerError)
			return
		}
		w.Header().Set("content-type", "application/json")
		_, _ = w.Write([]byte(spec))
	})

	port := os.Getenv("PORT")
	if port == "" {
		port = "3104"
	}
	_ = http.ListenAndServe("127.0.0.1:"+port, mux)
}
