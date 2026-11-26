from fastapi import Response

from contract import FORMAT, contract
from db import DB


def list_todos(user_id: int):
    rows = DB.execute(
        "SELECT id, user_id, title, completed, priority, due_date, notes FROM todos WHERE user_id = ? ORDER BY id",
        (user_id,),
    ).fetchall()
    todos = [
        contract.TodoView(
            id=row["id"],
            user_id=row["user_id"],
            title=row["title"],
            completed=bool(row["completed"]),
            priority=row["priority"],
            due_date=row["due_date"],
            notes=row["notes"],
        )
        for row in rows
    ]
    return Response(
        content=contract.encode_todo_list_view_host(contract.TodoListView(todos=todos), FORMAT),
        media_type="application/json",
    )
