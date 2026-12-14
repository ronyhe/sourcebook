# Todo List

This file defines the browser-side Todo feature. The JavaScript talks to the
generated Python API and keeps only the current filter locally. The API state is
in memory and resets whenever the server restarts.

The feature supports:

- Adding todos.
- Toggling completion.
- Deleting todos.
- Filtering all, active, and completed todos.

## Browser Module

```javascript -> static/app.js declarations
const state = {
  todos: [],
  filter: "all",
};

const form = document.querySelector("#todo-form");
const input = document.querySelector("#todo-input");
const filters = document.querySelector("#filters");
const list = document.querySelector("#todo-list");
const summary = document.querySelector("#summary");
const errorMessage = document.querySelector("#error-message");
```

```javascript -> static/app.js body
async function request(path, options = {}) {
  const response = await fetch(path, {
    ...options,
    headers: {
      "Content-Type": "application/json",
      ...options.headers,
    },
  });

  if (!response.ok) {
    const payload = await response.json().catch(() => ({}));
    throw new Error(payload.error || `Request failed with status ${response.status}.`);
  }

  return response.status === 204 ? null : response.json();
}

async function loadTodos() {
  state.todos = await request("/api/todos");
  render();
}

async function addTodo(title) {
  const todo = await request("/api/todos", {
    method: "POST",
    body: JSON.stringify({ title }),
  });
  state.todos.push(todo);
  render();
}

async function toggleTodo(todoId) {
  const updated = await request(`/api/todos/${todoId}/toggle`, { method: "POST" });
  state.todos = state.todos.map((todo) => (todo.id === updated.id ? updated : todo));
  render();
}

async function deleteTodo(todoId) {
  await request(`/api/todos/${todoId}`, { method: "DELETE" });
  state.todos = state.todos.filter((todo) => todo.id !== todoId);
  render();
}

function visibleTodos() {
  if (state.filter === "active") {
    return state.todos.filter((todo) => !todo.completed);
  }

  if (state.filter === "completed") {
    return state.todos.filter((todo) => todo.completed);
  }

  return state.todos;
}

function render() {
  list.replaceChildren();
  const todos = visibleTodos();

  if (todos.length === 0) {
    const emptyItem = document.createElement("li");
    emptyItem.className = "empty-state";
    emptyItem.textContent = "No todos to show.";
    list.append(emptyItem);
  } else {
    for (const todo of todos) {
      list.append(createTodoItem(todo));
    }
  }

  const activeCount = state.todos.filter((todo) => !todo.completed).length;
  summary.textContent =
    activeCount === 1 ? "1 active todo" : `${activeCount} active todos`;

  for (const button of filters.querySelectorAll("[data-filter]")) {
    button.setAttribute("aria-pressed", String(button.dataset.filter === state.filter));
  }
}

function createTodoItem(todo) {
  const item = document.createElement("li");
  item.className = todo.completed ? "todo-item is-completed" : "todo-item";

  const checkbox = document.createElement("input");
  checkbox.type = "checkbox";
  checkbox.checked = todo.completed;
  checkbox.setAttribute("aria-label", `Mark ${todo.title} complete`);
  checkbox.addEventListener("change", () => run(() => toggleTodo(todo.id)));

  const title = document.createElement("span");
  title.className = "todo-title";
  title.textContent = todo.title;

  const deleteButton = document.createElement("button");
  deleteButton.className = "delete-button";
  deleteButton.type = "button";
  deleteButton.textContent = "Delete";
  deleteButton.addEventListener("click", () => run(() => deleteTodo(todo.id)));

  item.append(checkbox, title, deleteButton);
  return item;
}

async function run(operation) {
  errorMessage.hidden = true;
  try {
    await operation();
  } catch (error) {
    errorMessage.textContent = error.message;
    errorMessage.hidden = false;
    await loadTodos().catch(() => {});
  }
}
```

```javascript -> static/app.js epilogue
form.addEventListener("submit", (event) => {
  event.preventDefault();
  const title = input.value;
  input.value = "";
  run(() => addTodo(title));
});

filters.addEventListener("click", (event) => {
  const button = event.target.closest("[data-filter]");
  if (button === null) {
    return;
  }

  state.filter = button.dataset.filter;
  render();
});

run(loadTodos);
```

## Feature Styles

These rules are appended after the page-level styles from `app.sb.md`.

```css -> static/styles.css body
.panel {
  border: 1px solid #d7e0e7;
  border-radius: 8px;
  background: #ffffff;
  box-shadow: 0 18px 45px rgb(23 32 42 / 12%);
  padding: 28px;
}

.todo-form {
  display: grid;
  grid-template-columns: 1fr auto;
  gap: 10px;
  margin-bottom: 18px;
}

.todo-form input {
  min-width: 0;
  border: 1px solid #b8c7d3;
  border-radius: 6px;
  padding: 11px 12px;
}

.todo-form button,
.filter-button {
  border: 1px solid #1f6feb;
  border-radius: 6px;
  background: #1f6feb;
  color: #ffffff;
  font-weight: 700;
  padding: 10px 14px;
}

.toolbar {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  margin-bottom: 18px;
}

.filter-button {
  background: #ffffff;
  color: #1f6feb;
}

.filter-button[aria-pressed="true"] {
  background: #1f6feb;
  color: #ffffff;
}

.todo-list {
  display: grid;
  gap: 8px;
  list-style: none;
  margin: 0;
  min-height: 52px;
  padding: 0;
}

.todo-item {
  display: grid;
  grid-template-columns: auto 1fr auto;
  align-items: center;
  gap: 10px;
  border: 1px solid #d7e0e7;
  border-radius: 6px;
  padding: 10px;
}

.todo-item.is-completed .todo-title {
  color: #7f8c8d;
  text-decoration: line-through;
}

.todo-title {
  overflow-wrap: anywhere;
}

.delete-button {
  border: 0;
  border-radius: 6px;
  background: #f7d8d8;
  color: #8a1f1f;
  padding: 8px 10px;
}

.empty-state,
.summary {
  color: #5d6d7e;
}

.summary {
  margin-top: 16px;
}

.error-message {
  border-radius: 6px;
  background: #f7d8d8;
  color: #8a1f1f;
  padding: 10px;
}

.sr-only {
  position: absolute;
  width: 1px;
  height: 1px;
  clip: rect(0, 0, 0, 0);
  overflow: hidden;
  white-space: nowrap;
}

@media (max-width: 520px) {
  .panel {
    padding: 20px;
  }

  .todo-form {
    grid-template-columns: 1fr;
  }
}
```
