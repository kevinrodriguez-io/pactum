from fastapi import Request, Response

from contract import FORMAT, contract
from db import DB


async def create_todo(user_id: int, request: Request):
    raw = await request.body()
    try:
        body = contract.decode_create_todo_body_host(raw, FORMAT)
    except contract.PactumBindErrorException as exc:
        error = exc.error
        if isinstance(error, contract.PactumBindErrorInvalid):
            payload = contract.encode_error_view_host(
                contract.ErrorView(code=error.code, reason=error.reason), FORMAT
            )
            return Response(content=payload, status_code=422, media_type="application/json")
        payload = contract.encode_error_view_host(
            contract.ErrorView(code="CODEC", reason=getattr(error, "reason", str(error))), FORMAT
        )
        return Response(content=payload, status_code=422, media_type="application/json")
    cursor = DB.execute(
        "INSERT INTO todos (user_id, title, completed, priority, due_date, notes) VALUES (?, ?, 0, ?, ?, ?)",
        (user_id, body.title, body.priority, body.due_date, body.notes),
    )
    DB.commit()
    view = contract.TodoView(
        id=cursor.lastrowid,
        user_id=user_id,
        title=body.title,
        completed=False,
        priority=body.priority,
        due_date=body.due_date,
        notes=body.notes,
    )
    return Response(
        content=contract.encode_todo_view_host(view, FORMAT),
        status_code=contract.route_of(contract.Endpoint.CREATE_TODO).status,
        media_type="application/json",
    )
