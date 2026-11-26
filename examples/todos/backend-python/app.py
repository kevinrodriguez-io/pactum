"""FastAPI host. Each route lives in handlers/."""

from fastapi import FastAPI

from handlers.create_todo import create_todo
from handlers.create_user import create_user
from handlers.list_todos import list_todos
from handlers.list_users import list_users

app = FastAPI()
app.get("/api/users")(list_users)
app.post("/api/users")(create_user)
app.get("/api/users/{user_id}/todos")(list_todos)
app.post("/api/users/{user_id}/todos")(create_todo)
