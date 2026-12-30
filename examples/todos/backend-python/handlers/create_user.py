from fastapi import Request, Response

from contract import FORMAT, contract
from db import DB


class SqliteUserStore:
    def email_available(self, email: str) -> tuple[bool, bool | contract.PactumBindError]:
        row = DB.execute(
            "SELECT 1 FROM users WHERE email = ? LIMIT 1", (email,)
        ).fetchone()
        return (True, row is None)


USER_STORE = SqliteUserStore()


async def create_user(request: Request):
    raw = await request.body()
    try:
        body = await contract.decode_create_user_body_server_async_host(
            raw, FORMAT, USER_STORE
        )
    except contract.PactumBindErrorException as exc:
        error = exc.error
        if isinstance(error, contract.PactumBindErrorInvalid):
            payload = contract.encode_error_view_host(
                contract.ErrorView(code=error.code, reason=error.reason), FORMAT
            )
            return Response(content=payload, status_code=422, media_type="application/json")
        if isinstance(error, contract.PactumBindErrorHost):
            payload = contract.encode_error_view_host(
                contract.ErrorView(code=error.code, reason=error.reason), FORMAT
            )
            return Response(content=payload, status_code=503, media_type="application/json")
        payload = contract.encode_error_view_host(
            contract.ErrorView(code="CODEC", reason=getattr(error, "reason", str(error))), FORMAT
        )
        return Response(content=payload, status_code=422, media_type="application/json")
    cursor = DB.execute(
        "INSERT INTO users (email, display_name) VALUES (?, ?)",
        (body.email, body.display_name),
    )
    DB.commit()
    view = contract.UserView(id=cursor.lastrowid, email=body.email, display_name=body.display_name)
    return Response(
        content=contract.encode_user_view_host(view, FORMAT),
        status_code=contract.route_of(contract.Endpoint.CREATE_USER).status,
        media_type="application/json",
    )
