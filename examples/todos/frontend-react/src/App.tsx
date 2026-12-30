import { type SubmitEvent, useEffect, useMemo, useState } from "react";
import { addTodo } from "./addTodo";
import { addUser } from "./addUser";
import { failureText } from "./failure";
import { loadTodos } from "./loadTodos";
import { loadUsers } from "./loadUsers";
import {
  evaluateTodoUrgency,
  validateTodoDraft,
  type TodoView,
  type UserView,
} from "./generated/todos_contract";

export function App() {
  const [users, setUsers] = useState<UserView[]>([]);
  const [userId, setUserId] = useState<bigint | null>(null);
  const [todos, setTodos] = useState<TodoView[]>([]);
  const [error, setError] = useState("");
  const [email, setEmail] = useState("");
  const [name, setName] = useState("");
  const [title, setTitle] = useState("");
  const [priority, setPriority] = useState("medium");
  const [due, setDue] = useState("");

  useEffect(() => {
    loadUsers().then(setUsers).catch((err: unknown) => setError(failureText(err)));
  }, []);

  useEffect(() => {
    if (userId == null) return;
    loadTodos(userId).then(setTodos).catch((err: unknown) => setError(failureText(err)));
  }, [userId]);

  async function onAddUser(event: SubmitEvent) {
    event.preventDefault();
    try {
      await addUser({ email, displayName: name });
      setError("");
      setUsers(await loadUsers());
    } catch (err) {
      setError(failureText(err));
    }
  }

  async function onAddTodo(event: SubmitEvent) {
    event.preventDefault();
    if (userId == null) return;
    try {
      await addTodo(userId, {
        title,
        priority,
        dueDate: due.trim() ? due : null,
        notes: "",
      });
      setError("");
      setTitle("");
      setTodos(await loadTodos(userId));
    } catch (err) {
      setError(failureText(err));
    }
  }

  const todayYmd = new Date().toISOString().slice(0, 10);
  const draftHint = useMemo(() => {
    if (!title.trim() && priority !== "high" && !due.trim()) return "";
    try {
      validateTodoDraft(title, priority, due || null, "");
      return "";
    } catch (err) {
      return failureText(err);
    }
  }, [title, priority, due]);

  const urgencyByTodoId = useMemo(
    () =>
      new Map(
        todos.map((todo) => [
          todo.id,
          evaluateTodoUrgency(todo.priority, todo.dueDate, todayYmd, todo.completed),
        ]),
      ),
    [todos, todayYmd],
  );

  return (
    <main>
      <h1>Todos</h1>
      <form onSubmit={onAddUser}>
        <input value={email} onChange={(event) => setEmail(event.target.value)} placeholder="email" />
        <input value={name} onChange={(event) => setName(event.target.value)} placeholder="name" />
        <button>Add user</button>
      </form>
      <select
        value={userId?.toString() ?? ""}
        onChange={(event) => setUserId(event.target.value ? BigInt(event.target.value) : null)}
      >
        <option value="">Choose a user</option>
        {users.map((user) => (
          <option key={user.id.toString()} value={user.id.toString()}>
            {user.displayName}
          </option>
        ))}
      </select>
      <form onSubmit={onAddTodo}>
        <input value={title} onChange={(event) => setTitle(event.target.value)} placeholder="todo" />
        <select value={priority} onChange={(event) => setPriority(event.target.value)}>
          <option>low</option>
          <option>medium</option>
          <option>high</option>
        </select>
        <input value={due} onChange={(event) => setDue(event.target.value)} placeholder="YYYY-MM-DD" />
        <button>Add todo</button>
      </form>
      {draftHint ? <p style={{ color: "#b45309" }}>Rule check: {draftHint}</p> : null}
      {error ? <p>{error}</p> : null}
      <ul>
        {todos.map((todo) => {
          const urgency = urgencyByTodoId.get(todo.id);
          return (
            <li key={todo.id.toString()}>
              {todo.title} ({todo.priority}
              {todo.dueDate ? `, due ${todo.dueDate}` : ""})
              {urgency ? ` — [${urgency.label}: ${urgency.score}]` : ""}
            </li>
          );
        })}
      </ul>
    </main>
  );
}
