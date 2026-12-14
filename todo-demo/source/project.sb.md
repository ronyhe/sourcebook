# Project Surface

This file defines the generated application's outer surface: its Python package
marker and the HTML document shown in the browser. The application has no
third-party dependencies and does not require a build step.

```python -> todo/__init__.py body
"""Todo demo domain package."""
```

```html -> static/index.html body
<!doctype html>
<html lang="en">
  <head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Sourcebook Todo</title>
    <link rel="stylesheet" href="/styles.css">
  </head>
  <body>
    <main class="app-shell">
      <header class="app-header">
        <p>Sourcebook demo</p>
        <h1>Todo</h1>
      </header>

      <section class="panel" aria-labelledby="todo-heading">
        <h2 id="todo-heading" class="sr-only">Todo list</h2>

        <form class="todo-form" id="todo-form">
          <label class="sr-only" for="todo-input">New todo</label>
          <input
            id="todo-input"
            name="title"
            type="text"
            autocomplete="off"
            placeholder="Add a task"
            required
          >
          <button type="submit">Add</button>
        </form>

        <div class="toolbar" id="filters" role="group" aria-label="Todo filters">
          <button class="filter-button" type="button" data-filter="all" aria-pressed="true">All</button>
          <button class="filter-button" type="button" data-filter="active" aria-pressed="false">Active</button>
          <button class="filter-button" type="button" data-filter="completed" aria-pressed="false">Completed</button>
        </div>

        <p class="error-message" id="error-message" role="alert" hidden></p>
        <ul class="todo-list" id="todo-list"></ul>
        <footer class="summary" id="summary"></footer>
      </section>
    </main>

    <script type="module" src="/app.js"></script>
  </body>
</html>
```
