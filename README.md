# Sourcebook - Context is Code is Context

Sourcebook revives the literate programming concept - at the right time.

Donald Knuth's idea of literate programming put the explanation of a program first, with source code interleaved inside
the prose. The idea never became a mainstream software practice. One likely reason is that keeping documentation and
code synchronized is a major challenge.

That constraint has changed. Modern LLM coding agents work better when the codebase includes the surrounding intent,
tradeoffs, examples, and constraints. Moreover, they make it practical to keep documentation and code synchronized.

Sourcebook explores that model:

> Write the system as Markdown. Generate the executable source tree from the
> code snippets inside it.

## Core Model

Markdown files are the source of truth.

Traditional source files are generated artifacts. They should not be edited by hand. If a generated file needs to
change, the corresponding Markdown should be changed and Sourcebook should regenerate the artifact.

A fenced code block can target a generated file and a section within that file. Its info string uses the fixed `->`
operator followed by the output file and section as positional operands:

````markdown
```ts -> src/math/add.ts prologue
export function add(a: number, b: number) {
  return a + b
}
```
````

Sourcebook reads Markdown, extracts the targeted snippets, groups them by output file and section, and writes ordinary
files that can be compiled, tested, and run by existing tools.

Sourcebook recognizes two forms of fenced code block: ` ```-> file section ` and
` ```language -> file section `. The output file and section are required; any additional tokens are currently ignored.
Recognized blocks are extracted even when nested inside lists or blockquotes. Other fenced code block and indented code
blocks are treated as ordinary documentation.

## Sections

Sections are ordered buckets used to assemble a generated file. By default, the sections are prologue, declarations,
body, and epilogue, in that order. The `sections` configuration field can replace these defaults with a custom ordered
list.

Multiple snippets may target the same file. Multiple snippets may also target the same section of the same file.
Sourcebook should assemble them deterministically, even when the semantic order inside a section does not matter to the
target language.

Determinism matters because generated artifacts should be reproducible.

## Configuration

Sourcebook looks for `sourcebook.toml` in the current working directory. All fields are optional; the following
configuration shows their default values:

```toml
root_dir = "."
files = ["**/*.sb.md"]
out_dir = "out"
sections = ["prologue", "declarations", "body", "epilogue"]
```

If the default configuration file does not exist, Sourcebook behaves as though it contained the configuration above.

A different configuration file can be selected explicitly:

```bash
sourcebook --config path/to/sourcebook.toml
```

`sections` defines the complete ordered list of valid sections. When specified, it replaces the default list rather than
extending it. The array order determines the order in which sections are written to generated files. For example:

```toml
sections = ["header", "imports", "types", "implementation", "footer"]
```

With this configuration, the default section names are no longer valid. A snippet that references a section not in the
configured list is an error. Empty and duplicate section names are also errors.

`root_dir` is the base directory for file discovery. `root_dir` and `out_dir`
are resolved relative to the directory containing the configuration file. When no configuration file exists, they are
resolved relative to the current working directory.

Entries in `files` are matched against paths relative to `root_dir`. Patterns beginning with `!` exclude matching files.
Patterns are evaluated in order, and later matches take precedence.

Sourcebook does not implicitly apply `.gitignore`, global Git exclusions, or hidden-file filtering. Symbolic links are
not followed. Matched files are processed in a deterministic order.

## Structured Formats

Not all generated artifacts are plain source files.

For structured formats such as JSON, concatenating snippets is not enough. Sourcebook will need simple, predictable ways
to merge fragments. The general model for structured formats is still undecided.

### Temporary jq JSON Composition

As an explicitly temporary measure, Sourcebook composes output paths whose extension is `.json` with the external `jq`
executable. Projects that generate JSON therefore require `jq` to be available on `PATH`; all other outputs continue to
use normal section concatenation.

Each snippet targeting a JSON output must be a complete JSON object. Sourcebook passes the ordered fragments to `jq`,
recursively merges objects, concatenates arrays, and sorts object keys in the generated output. Array order follows the
normal Sourcebook order: configured section order, then input file path order, then snippet order within each input file.

For example, two narrative files can contribute independent fragments to the same output:

````markdown
```json -> config/policy.json body
{
  "roles": {
    "agent": { "permissions": ["tickets.read"] }
  },
  "routes": [
    { "method": "GET", "path": "/tickets" }
  ]
}
```
````

````markdown
```json -> config/policy.json body
{
  "roles": {
    "manager": { "permissions": ["tickets.read", "tickets.assign"] }
  },
  "routes": [
    { "method": "POST", "path": "/tickets" }
  ]
}
```
````

Competing scalar values or incompatible value types at the same path are rejected rather than silently overwritten. For
example, fragments that assign both `24` and `48` to `/policy/sla_hours` cause generation to fail. Arrays are the one
intentional exception: contributions to the same array are appended in deterministic order.

This is not the intended general structured-format architecture. It deliberately exposes the external `jq` dependency,
supports JSON only, and may be replaced or removed after the structured-format experiments provide evidence for a more
complete design.

## Initial Plan

- A project has a simple TOML file which specifies the output dir and the globs for the files to be included and
  excluded.
- It doesn't have to exist, we should have sensible defaults.
- The convention for file suffix is `.sb.md`. This will allow editors to correctly format the Markdown.
- The initial program should extract snippets and write generated files.

## Tests

Run the test suite with:

```bash
cargo test
```

Python 3 is required to run the Todo demo integration test. The test looks for
`python3` and then `python`. Set `SOURCEBOOK_TEST_PYTHON` to use a specific
interpreter instead.

## Todo Demo

`todo-demo/` is a guiding example for Sourcebook's design. It is not part of Sourcebook's implementation.

The demo uses `.sb.md` files to define a small Todo web application. Its purpose is to pressure-test the file assembly
model with a real feature split across Python, JavaScript, CSS, and HTML. The generated application uses only the Python
standard library and keeps its state in memory, so it requires no package installation, build step, or persistence
service.

By the end of phase one, the demo should support this process without errors:

```bash
cd todo-demo
sourcebook
cd generated
python3 -m unittest discover -s tests
python3 app.py
```

## Open Questions and Future Considerations

- Determinism
    - Will it prevent multithreaded performance opportunities?
    - What happens when the order inside a section matters?

- Non-concatenative
    - jq solves JSON. But what about other formats? Perhaps we can generalize this concept to other cmd utils?

- Architecture
    - A simple input -> output model is good for now. But perhaps a query/pull model should be adopted later on for LSP.
      This is what modern compilers do, I think.

- Configuration
    - Should we somehow auto-exclude the output directory? Right now, we discover files and then handle them in two
      separate phases. If we change architecture in this regard, we may create infinite loops unless we handle the
      issue.

- Syntax
    - Should the fixed `->` operator become configurable if it conflicts with another info-string convention?
    - Right now file and section are positional operands to the snippet operator. Should we use named instead? In
      addition? If so, how? key-value pairs? Some complete format like json or ini?
    - Perhaps we should support some sort of indication that we're continuing the previous file and/or section to avoid
      repetition?
        - That adds _some_ contextuality. For example, moving a section may change meaning.
        - Will it assist or hinder agents?
    - In the future, should a Markdown file be able to declare an output path prefix so snippets can use shorter paths
      while their targets remain relative to `out_dir`?
        - Before adding this, assess whether the extra context will help or hinder agents.

- Source maps
    - Should we generate them?
    - Do they exist in other languages other than JS?
