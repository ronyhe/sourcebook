# Application Server

This file owns the application bootstrap: a small standard-library HTTP server,
the in-memory Todo API, and the page-level styles. Restarting the server clears
all todos by design.

## Imports

```python -> app.py prologue
import json
from http import HTTPStatus
from http.server import HTTPServer, SimpleHTTPRequestHandler
from pathlib import Path
from typing import Any, Dict, Optional
from urllib.parse import urlparse

from todo.domain import TodoList
```

## Application State

```python -> app.py declarations
HOST = "127.0.0.1"
PORT = 8000
STATIC_DIR = Path(__file__).resolve().parent / "static"
TODOS = TodoList()
```

## Request Handler

The API exposes collection operations and a dedicated toggle action. Static
requests are served from the generated `static/` directory.

```python -> app.py body
class TodoRequestHandler(SimpleHTTPRequestHandler):
    def __init__(self, *args: Any, **kwargs: Any) -> None:
        super().__init__(*args, directory=str(STATIC_DIR), **kwargs)

    def do_GET(self) -> None:
        if self._path() == "/api/todos":
            self._send_json([todo.to_dict() for todo in TODOS.all()])
            return

        if self._path() == "/":
            self.path = "/index.html"

        super().do_GET()

    def do_POST(self) -> None:
        path = self._path()

        if path == "/api/todos":
            try:
                payload = self._read_json()
                todo = TODOS.create(payload.get("title", ""))
            except (TypeError, ValueError):
                self._send_json(
                    {"error": "A non-empty title is required."},
                    HTTPStatus.BAD_REQUEST,
                )
                return

            self._send_json(todo.to_dict(), HTTPStatus.CREATED)
            return

        todo_id = self._todo_id(path, "/toggle")
        if todo_id is not None:
            try:
                todo = TODOS.toggle(todo_id)
            except KeyError:
                self._send_not_found()
                return

            self._send_json(todo.to_dict())
            return

        self._send_not_found()

    def do_DELETE(self) -> None:
        todo_id = self._todo_id(self._path())
        if todo_id is None:
            self._send_not_found()
            return

        try:
            TODOS.delete(todo_id)
        except KeyError:
            self._send_not_found()
            return

        self.send_response(HTTPStatus.NO_CONTENT)
        self.end_headers()

    def _path(self) -> str:
        return urlparse(self.path).path

    def _todo_id(self, path: str, suffix: str = "") -> Optional[str]:
        parts = path.strip("/").split("/")
        expected_length = 4 if suffix else 3
        if len(parts) != expected_length or parts[:2] != ["api", "todos"]:
            return None

        if suffix and parts[3] != suffix.strip("/"):
            return None

        return parts[2]

    def _read_json(self) -> Dict[str, Any]:
        content_length = int(self.headers.get("Content-Length", "0"))
        raw_body = self.rfile.read(content_length)
        payload = json.loads(raw_body)
        if not isinstance(payload, dict):
            raise TypeError("request body must be a JSON object")
        return payload

    def _send_json(
        self,
        payload: Any,
        status: HTTPStatus = HTTPStatus.OK,
    ) -> None:
        body = json.dumps(payload).encode("utf-8")
        self.send_response(status)
        self.send_header("Content-Type", "application/json; charset=utf-8")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def _send_not_found(self) -> None:
        self._send_json({"error": "Todo not found."}, HTTPStatus.NOT_FOUND)
```

## Startup

```python -> app.py epilogue
def main() -> None:
    server = HTTPServer((HOST, PORT), TodoRequestHandler)
    print(f"Sourcebook Todo is running at http://{HOST}:{PORT}")
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        pass
    finally:
        server.server_close()


if __name__ == "__main__":
    main()
```

## Page Styles

These rules establish the page shell. Feature-specific Todo styles are appended
to the same generated stylesheet by the Todo List document.

```css -> static/styles.css prologue
:root {
  color: #17202a;
  background: #f4f7f9;
  font-family:
    Inter, ui-sans-serif, system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI",
    sans-serif;
  font-synthesis: none;
  text-rendering: optimizeLegibility;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  min-width: 320px;
  min-height: 100vh;
}

button,
input {
  font: inherit;
}

button {
  cursor: pointer;
}

.app-shell {
  width: min(100% - 32px, 680px);
  margin: 0 auto;
  padding: 48px 0;
}

.app-header {
  margin-bottom: 18px;
}

.app-header p {
  margin: 0 0 6px;
  color: #5d6d7e;
  font-size: 0.78rem;
  font-weight: 700;
  letter-spacing: 0.08em;
  text-transform: uppercase;
}

.app-header h1 {
  margin: 0;
  font-size: 2.2rem;
  line-height: 1;
}
```
