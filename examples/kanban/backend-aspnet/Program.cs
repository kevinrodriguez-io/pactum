using System.Net.WebSockets;
using KanbanBackend;
using Pactum.KanbanContract;

var port = Environment.GetEnvironmentVariable("PORT") ?? "3106";
var sqlitePath = Environment.GetEnvironmentVariable("SQLITE_PATH") ?? "kanban.sqlite";

var builder = WebApplication.CreateBuilder(args);
builder.Services.AddCors();
builder.Services.AddSingleton(new BoardDb(sqlitePath));
builder.Services.AddSingleton<BoardHub>();
builder.WebHost.UseUrls($"http://127.0.0.1:{port}");

var app = builder.Build();
app.UseCors(policy => policy.AllowAnyOrigin().AllowAnyMethod().AllowAnyHeader());
app.UseWebSockets();

var listRoute = KanbanContract.RouteOf(Endpoint.ListCards);
var createRoute = KanbanContract.RouteOf(Endpoint.CreateCard);
var deleteRoute = KanbanContract.RouteOf(Endpoint.DeleteCard);

app.MapGet(listRoute.Path, (BoardDb db) =>
{
    var bytes = KanbanContract.EncodeCardListViewHost(
        new CardListView(db.ListCards()),
        HostFormat.Json
    );
    return Results.Bytes(bytes, "application/json", statusCode: listRoute.Status);
});

app.MapPost(createRoute.Path, async (HttpRequest req, BoardDb db, BoardHub hub) =>
{
    using var ms = new MemoryStream();
    await req.Body.CopyToAsync(ms);
    var raw = ms.ToArray();

    CreateCardBody body;
    try
    {
        body = KanbanContract.DecodeCreateCardBodyHost(raw, HostFormat.Json);
        body = KanbanContract.ValidateCardDraft(
            body.Title,
            body.Column,
            body.Assignee,
            db.CountInColumn("doing")
        );
    }
    catch (PactumBindErrorException ex) when (ex.Error is PactumBindError.Invalid invalid)
    {
        var errBytes = KanbanContract.EncodeErrorViewHost(
            new ErrorView(invalid.Code, invalid.Reason),
            HostFormat.Json
        );
        return Results.Bytes(errBytes, "application/json", statusCode: StatusCodes.Status422UnprocessableEntity);
    }
    catch (PactumBindErrorException ex)
    {
        var errBytes = KanbanContract.EncodeErrorViewHost(
            new ErrorView("CODEC", ex.Message),
            HostFormat.Json
        );
        return Results.Bytes(errBytes, "application/json", statusCode: StatusCodes.Status422UnprocessableEntity);
    }

    var card = db.CreateCard(body);
    await hub.BroadcastEventAsync(new BoardEvent.CardCreated(card));

    var viewBytes = KanbanContract.EncodeCardViewHost(card, HostFormat.Json);
    return Results.Bytes(viewBytes, "application/json", statusCode: createRoute.Status);
});

app.MapDelete(deleteRoute.Path, async (long id, BoardDb db, BoardHub hub) =>
{
    var ok = db.DeleteCard(id);
    if (ok)
    {
        await hub.BroadcastEventAsync(new BoardEvent.CardDeleted(id));
    }
    var bytes = KanbanContract.EncodeOkViewHost(new OkView(ok), HostFormat.Json);
    return Results.Bytes(bytes, "application/json", statusCode: deleteRoute.Status);
});

app.MapGet("/openapi.json", () =>
    Results.Content(KanbanContract.ContractOpenapiJsonHost(), "application/json")
);

app.Map("/ws/board", async (HttpContext ctx, BoardDb db, BoardHub hub) =>
{
    if (!ctx.WebSockets.IsWebSocketRequest)
    {
        ctx.Response.StatusCode = StatusCodes.Status400BadRequest;
        return;
    }

    using var socket = await ctx.WebSockets.AcceptWebSocketAsync();
    var clientId = hub.Add(socket);
    var buffer = new byte[4096];

    try
    {
        while (socket.State == WebSocketState.Open)
        {
            using var ms = new MemoryStream();
            WebSocketReceiveResult result;
            do
            {
                result = await socket.ReceiveAsync(buffer, ctx.RequestAborted);
                if (result.MessageType == WebSocketMessageType.Close)
                {
                    await socket.CloseAsync(
                        WebSocketCloseStatus.NormalClosure,
                        "bye",
                        CancellationToken.None
                    );
                    return;
                }
                ms.Write(buffer, 0, result.Count);
            }
            while (!result.EndOfMessage);

            BoardCommand command;
            try
            {
                command = KanbanContract.DecodeBoardCommandHost(ms.ToArray(), HostFormat.Json);
            }
            catch (PactumBindErrorException ex) when (ex.Error is PactumBindError.Invalid invalid)
            {
                await hub.SendErrorAsync(socket, invalid.Code, invalid.Reason, ctx.RequestAborted);
                continue;
            }
            catch (PactumBindErrorException ex)
            {
                await hub.SendErrorAsync(socket, "CODEC", ex.Message, ctx.RequestAborted);
                continue;
            }

            CardView? updated;
            if (command is BoardCommand.MoveCard move)
            {
                var existing = db.FindCard(move.Id);
                if (existing is null)
                {
                    await hub.SendErrorAsync(socket, "NOT_FOUND", "card not found", ctx.RequestAborted);
                    continue;
                }
                string targetColumn;
                try
                {
                    targetColumn = KanbanContract.ValidateCardMove(
                        existing.Column,
                        move.Column,
                        existing.Assignee,
                        db.CountInColumn("doing")
                    );
                }
                catch (PactumBindErrorException ex) when (ex.Error is PactumBindError.Invalid invalid)
                {
                    await hub.SendErrorAsync(socket, invalid.Code, invalid.Reason, ctx.RequestAborted);
                    continue;
                }
                updated = db.MoveCard(move.Id, targetColumn);
            }
            else if (command is BoardCommand.AssignCard assign)
            {
                updated = db.AssignCard(assign.Id, assign.Assignee);
            }
            else
            {
                updated = null;
            }

            if (updated is null)
            {
                await hub.SendErrorAsync(socket, "NOT_FOUND", "card not found", ctx.RequestAborted);
                continue;
            }

            await hub.BroadcastEventAsync(new BoardEvent.CardUpdated(updated), ctx.RequestAborted);
        }
    }
    catch (OperationCanceledException)
    {
    }
    finally
    {
        hub.Remove(clientId);
    }
});

app.Run();
