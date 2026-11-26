from fastapi import Response

from contract import FORMAT, contract
from db import DB


def list_users():
    rows = DB.execute("SELECT id, email, display_name FROM users ORDER BY id").fetchall()
    view = contract.UserListView(
        users=[
            contract.UserView(id=row["id"], email=row["email"], display_name=row["display_name"])
            for row in rows
        ]
    )
    return Response(content=contract.encode_user_list_view_host(view, FORMAT), media_type="application/json")
