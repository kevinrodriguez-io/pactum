"""FastAPI host. Binds routes using the `Endpoint` enum and `route_of` exported by `todos_contract`."""

from fastapi import FastAPI, Response

from contract import Endpoint, contract
from handlers.create_todo import create_todo
from handlers.create_user import create_user
from handlers.list_todos import list_todos
from handlers.list_users import list_users

LIST_USERS = contract.route_of(Endpoint.LIST_USERS)
CREATE_USER = contract.route_of(Endpoint.CREATE_USER)
LIST_TODOS = contract.route_of(Endpoint.LIST_TODOS)
CREATE_TODO = contract.route_of(Endpoint.CREATE_TODO)

app = FastAPI()
app.add_api_route(LIST_USERS.path, list_users, methods=[LIST_USERS.method], status_code=LIST_USERS.status)
app.add_api_route(CREATE_USER.path, create_user, methods=[CREATE_USER.method], status_code=CREATE_USER.status)
app.add_api_route(LIST_TODOS.path, list_todos, methods=[LIST_TODOS.method], status_code=LIST_TODOS.status)
app.add_api_route(CREATE_TODO.path, create_todo, methods=[CREATE_TODO.method], status_code=CREATE_TODO.status)


@app.get("/openapi.json")
def openapi_spec():
    return Response(
        content=contract.contract_openapi_json_host(),
        media_type="application/json",
    )
