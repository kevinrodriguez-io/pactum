using System.Collections.Concurrent;
using System.Net.WebSockets;
using uniffi.kanban_contract;

namespace KanbanBackend;

internal sealed class BoardHub
{
    private readonly ConcurrentDictionary<Guid, WebSocket> _sockets = new();

    public Guid Add(WebSocket socket)
    {
        var id = Guid.NewGuid();
        _sockets[id] = socket;
        return id;
    }

    public void Remove(Guid id) => _sockets.TryRemove(id, out _);

    public async Task BroadcastEventAsync(BoardEvent ev, CancellationToken ct = default)
    {
        var payload = KanbanContractMethods.EncodeBoardServerFrameHost(
            new BoardServerFrame.Event(ev),
            HostFormat.Json
        );
        await BroadcastRawAsync(payload, ct);
    }

    public async Task SendErrorAsync(WebSocket socket, string code, string reason, CancellationToken ct = default)
    {
        if (socket.State != WebSocketState.Open)
        {
            return;
        }
        var payload = KanbanContractMethods.EncodeBoardServerFrameHost(
            new BoardServerFrame.Error(code, reason),
            HostFormat.Json
        );
        await socket.SendAsync(payload, WebSocketMessageType.Text, endOfMessage: true, ct);
    }

    private async Task BroadcastRawAsync(byte[] payload, CancellationToken ct)
    {
        foreach (var (clientId, socket) in _sockets)
        {
            if (socket.State != WebSocketState.Open)
            {
                _sockets.TryRemove(clientId, out _);
                continue;
            }
            try
            {
                await socket.SendAsync(payload, WebSocketMessageType.Text, endOfMessage: true, ct);
            }
            catch
            {
                _sockets.TryRemove(clientId, out _);
            }
        }
    }
}
