from fastapi import Request, Response

from contract import FORMAT, contract
from db import DB


async def create_user(request: Request):
    raw = await request.body()
    try:
        body = contract.decode_create_user_body_host(raw, FORMAT)
    except contract.WireBindError as error:
        return Response(content=str(error).encode(), status_code=422, media_type="text/plain")
    cursor = DB.execute(
        "INSERT INTO users (email, display_name) VALUES (?, ?)",
        (body.email, body.display_name),
    )
    DB.commit()
    view = contract.UserView(id=cursor.lastrowid, email=body.email, display_name=body.display_name)
    return Response(content=contract.encode_user_view_host(view, FORMAT), status_code=201, media_type="application/json")
