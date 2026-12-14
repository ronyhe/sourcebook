# Todo Domain

This file defines the Todo feature's in-memory state model and its tests. The
state deliberately lives only for the lifetime of the Python process; the demo
has no persistence layer.

## Domain Module

```python -> todo/domain.py prologue
from dataclasses import asdict, dataclass
from typing import Any, Dict, List
from uuid import uuid4
```

```python -> todo/domain.py declarations
@dataclass
class Todo:
    id: str
    title: str
    completed: bool = False

    def to_dict(self) -> Dict[str, Any]:
        return asdict(self)
```

```python -> todo/domain.py body
class TodoList:
    def __init__(self) -> None:
        self._todos: Dict[str, Todo] = {}

    def all(self) -> List[Todo]:
        return list(self._todos.values())

    def create(self, title: str) -> Todo:
        if not isinstance(title, str):
            raise TypeError("title must be a string")

        clean_title = title.strip()
        if not clean_title:
            raise ValueError("title cannot be empty")

        todo = Todo(id=str(uuid4()), title=clean_title)
        self._todos[todo.id] = todo
        return todo

    def toggle(self, todo_id: str) -> Todo:
        todo = self._get(todo_id)
        todo.completed = not todo.completed
        return todo

    def delete(self, todo_id: str) -> None:
        self._get(todo_id)
        del self._todos[todo_id]

    def _get(self, todo_id: str) -> Todo:
        try:
            return self._todos[todo_id]
        except KeyError:
            raise KeyError(f"unknown todo: {todo_id}") from None
```

## Domain Tests

The tests are generated beside the application and run with Python's built-in
`unittest` module.

```python -> tests/test_domain.py prologue
import unittest

from todo.domain import TodoList
```

```python -> tests/test_domain.py body
class TodoListTests(unittest.TestCase):
    def setUp(self) -> None:
        self.todos = TodoList()

    def test_create_trims_the_title(self) -> None:
        todo = self.todos.create("  Read the Sourcebook  ")

        self.assertEqual(todo.title, "Read the Sourcebook")
        self.assertFalse(todo.completed)
        self.assertEqual(self.todos.all(), [todo])

    def test_create_rejects_an_empty_title(self) -> None:
        with self.assertRaises(ValueError):
            self.todos.create("   ")

    def test_toggle_changes_completion(self) -> None:
        todo = self.todos.create("Generate the demo")

        self.assertTrue(self.todos.toggle(todo.id).completed)
        self.assertFalse(self.todos.toggle(todo.id).completed)

    def test_delete_removes_a_todo(self) -> None:
        todo = self.todos.create("Delete me")

        self.todos.delete(todo.id)

        self.assertEqual(self.todos.all(), [])

    def test_unknown_todos_are_rejected(self) -> None:
        with self.assertRaises(KeyError):
            self.todos.toggle("missing")

        with self.assertRaises(KeyError):
            self.todos.delete("missing")


if __name__ == "__main__":
    unittest.main()
```
