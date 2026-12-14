# Todo Web Demo

This demo is a guiding example for Sourcebook's initial file assembly model.

The source files live under `source/`. Each `.sb.md` file owns a coherent piece
of the application. Sourcebook generates a web application that uses only the
Python standard library and plain HTML, CSS, and JavaScript. It has no package
installation or build step.

The main example is `source/features/todos/todo-list.sb.md`. It defines the Todo
browser behavior and feature styling, showing how one Markdown file can explain
and generate connected artifacts in different languages. The generated
stylesheet also combines snippets from application-level and feature-level
documents through Sourcebook's ordered sections.

The generated Python server keeps todos in memory. Restarting it resets the
list; persistence is intentionally outside the scope of the demo.

Once Sourcebook's core extractor is ready, the complete workflow should be:

```bash
sourcebook
cd generated
python3 -m unittest discover -s tests
python3 app.py
```

The application will be available at <http://127.0.0.1:8000>.

Python 3 is required to run the demo's integration test. The test looks for
`python3` and then `python`; set `SOURCEBOOK_TEST_PYTHON` to use a specific
interpreter instead. It generates the application, runs its Python test suite,
and removes the generated files afterward.
