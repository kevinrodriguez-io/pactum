package handlers

import (
	"encoding/json"
	"net/http"

	contract "bookmarks/internal/bookmarks_contract"
)

func (server *Server) List(w http.ResponseWriter, _ *http.Request) {
	rows, err := server.DB.Query(`SELECT id, url, title, tags, rating FROM bookmarks ORDER BY id`)
	if err != nil {
		http.Error(w, err.Error(), http.StatusInternalServerError)
		return
	}
	defer rows.Close()

	list := contract.BookmarkListView{}
	for rows.Next() {
		var item contract.BookmarkView
		var tags string
		var rating int
		if err := rows.Scan(&item.Id, &item.Url, &item.Title, &tags, &rating); err != nil {
			http.Error(w, err.Error(), http.StatusInternalServerError)
			return
		}
		_ = json.Unmarshal([]byte(tags), &item.Tags)
		item.Rating = uint8(rating)
		list.Bookmarks = append(list.Bookmarks, item)
	}
	if list.Bookmarks == nil {
		list.Bookmarks = []contract.BookmarkView{}
	}
	bytes, err := contract.EncodeBookmarkListViewHost(list, contract.HostFormatJson)
	if err != nil {
		http.Error(w, err.Error(), http.StatusInternalServerError)
		return
	}
	w.Header().Set("content-type", "application/json")
	w.WriteHeader(http.StatusOK)
	_, _ = w.Write(bytes)
}
