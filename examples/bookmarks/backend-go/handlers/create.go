package handlers

import (
	"encoding/json"
	"io"
	"net/http"

	contract "bookmarks/internal/bookmarks_contract"
)

func (server *Server) Create(w http.ResponseWriter, request *http.Request) {
	raw, _ := io.ReadAll(request.Body)
	body, err := contract.DecodeCreateBookmarkBodyHost(raw, contract.HostFormatJson)
	if err != nil {
		http.Error(w, err.Error(), http.StatusUnprocessableEntity)
		return
	}
	tags, _ := json.Marshal(body.Tags)
	result, err := server.DB.Exec(
		`INSERT INTO bookmarks (url, title, tags, rating) VALUES (?, ?, ?, ?)`,
		body.Url, body.Title, string(tags), body.Rating,
	)
	if err != nil {
		http.Error(w, err.Error(), http.StatusInternalServerError)
		return
	}
	id, _ := result.LastInsertId()
	view := contract.BookmarkView{
		Id: id, Url: body.Url, Title: body.Title, Tags: body.Tags, Rating: body.Rating,
	}
	bytes, err := contract.EncodeBookmarkViewHost(view, contract.HostFormatJson)
	if err != nil {
		http.Error(w, err.Error(), http.StatusInternalServerError)
		return
	}
	w.Header().Set("content-type", "application/json")
	w.WriteHeader(http.StatusCreated)
	_, _ = w.Write(bytes)
}
