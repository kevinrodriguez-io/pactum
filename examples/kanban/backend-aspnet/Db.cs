using Microsoft.Data.Sqlite;
using uniffi.kanban_contract;

namespace KanbanBackend;

internal sealed class BoardDb
{
    private readonly string _connectionString;
    private readonly object _gate = new();

    public BoardDb(string sqlitePath)
    {
        _connectionString = $"Data Source={sqlitePath}";
        lock (_gate)
        {
            using var conn = Open();
            using var cmd = conn.CreateCommand();
            cmd.CommandText = """
                CREATE TABLE IF NOT EXISTS cards (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    title TEXT NOT NULL,
                    column_id TEXT NOT NULL,
                    assignee TEXT NULL
                );
                """;
            cmd.ExecuteNonQuery();
        }
    }

    private SqliteConnection Open()
    {
        var conn = new SqliteConnection(_connectionString);
        conn.Open();
        return conn;
    }

    public CardView[] ListCards()
    {
        lock (_gate)
        {
            using var conn = Open();
            using var cmd = conn.CreateCommand();
            cmd.CommandText = "SELECT id, title, column_id, assignee FROM cards ORDER BY id";
            using var reader = cmd.ExecuteReader();
            var list = new List<CardView>();
            while (reader.Read())
            {
                list.Add(new CardView(
                    Id: reader.GetInt64(0),
                    Title: reader.GetString(1),
                    Column: reader.GetString(2),
                    Assignee: reader.IsDBNull(3) ? null : reader.GetString(3)
                ));
            }
            return list.ToArray();
        }
    }

    public CardView CreateCard(CreateCardBody body)
    {
        lock (_gate)
        {
            using var conn = Open();
            using var cmd = conn.CreateCommand();
            cmd.CommandText = """
                INSERT INTO cards (title, column_id, assignee)
                VALUES ($title, $column, $assignee);
                SELECT last_insert_rowid();
                """;
            cmd.Parameters.AddWithValue("$title", body.Title);
            cmd.Parameters.AddWithValue("$column", body.Column);
            cmd.Parameters.AddWithValue("$assignee", (object?)body.Assignee ?? DBNull.Value);
            var id = (long)(cmd.ExecuteScalar() ?? 0L);
            return new CardView(Id: id, Title: body.Title, Column: body.Column, Assignee: body.Assignee);
        }
    }

    public CardView? MoveCard(long id, string column)
    {
        lock (_gate)
        {
            using var conn = Open();
            using var update = conn.CreateCommand();
            update.CommandText = "UPDATE cards SET column_id = $column WHERE id = $id";
            update.Parameters.AddWithValue("$column", column);
            update.Parameters.AddWithValue("$id", id);
            if (update.ExecuteNonQuery() == 0)
            {
                return null;
            }
            return FindCardLocked(conn, id);
        }
    }

    public CardView? AssignCard(long id, string? assignee)
    {
        lock (_gate)
        {
            using var conn = Open();
            using var update = conn.CreateCommand();
            update.CommandText = "UPDATE cards SET assignee = $assignee WHERE id = $id";
            update.Parameters.AddWithValue("$assignee", (object?)assignee ?? DBNull.Value);
            update.Parameters.AddWithValue("$id", id);
            if (update.ExecuteNonQuery() == 0)
            {
                return null;
            }
            return FindCardLocked(conn, id);
        }
    }

    public CardView? FindCard(long id)
    {
        lock (_gate)
        {
            using var conn = Open();
            return FindCardLocked(conn, id);
        }
    }

    public uint CountInColumn(string column)
    {
        lock (_gate)
        {
            using var conn = Open();
            using var cmd = conn.CreateCommand();
            cmd.CommandText = "SELECT COUNT(*) FROM cards WHERE column_id = $column";
            cmd.Parameters.AddWithValue("$column", column);
            return Convert.ToUInt32(cmd.ExecuteScalar() ?? 0);
        }
    }

    public bool DeleteCard(long id)
    {
        lock (_gate)
        {
            using var conn = Open();
            using var del = conn.CreateCommand();
            del.CommandText = "DELETE FROM cards WHERE id = $id";
            del.Parameters.AddWithValue("$id", id);
            return del.ExecuteNonQuery() > 0;
        }
    }

    private static CardView? FindCardLocked(SqliteConnection conn, long id)
    {
        using var query = conn.CreateCommand();
        query.CommandText = "SELECT id, title, column_id, assignee FROM cards WHERE id = $id";
        query.Parameters.AddWithValue("$id", id);
        using var reader = query.ExecuteReader();
        if (!reader.Read())
        {
            return null;
        }
        return new CardView(
            Id: reader.GetInt64(0),
            Title: reader.GetString(1),
            Column: reader.GetString(2),
            Assignee: reader.IsDBNull(3) ? null : reader.GetString(3)
        );
    }
}
