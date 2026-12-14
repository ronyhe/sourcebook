use anyhow::{Context, Result, bail};
use path_clean::PathClean;
use pulldown_cmark::{CodeBlockKind, Event, Parser, Tag, TagEnd};
use std::path::{Component, Path, PathBuf};

const SNIPPET_OPERATOR: &str = "->";

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Snippet {
    file: PathBuf,
    section: String,
    content: String,
}

impl Snippet {
    pub fn new(file: &Path, section: String, content: String) -> Result<Self> {
        let file = validate_snippet_file_path(file)?;
        Ok(Self {
            file,
            section,
            content,
        })
    }

    pub fn into_parts(self) -> (PathBuf, String, String) {
        (self.file, self.section, self.content)
    }
}

pub fn extract_snippets(markdown: &str) -> impl Iterator<Item = Result<Snippet>> {
    let mut parser = Parser::new(markdown);
    let mut current: Option<Snippet> = None;

    std::iter::from_fn(move || {
        for event in parser.by_ref() {
            match event {
                Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info))) => {
                    match parse_snippet_info(&info) {
                        Ok(Some((file, section))) => {
                            let snippet = Snippet::new(&file, section, String::new())
                                .context("Failed to create snippet");
                            match snippet {
                                Ok(snippet) => current = Some(snippet),
                                Err(e) => return Some(Err(e)),
                            }
                        }
                        Ok(None) => {
                            // Not a sourcebook snippet, ignore
                        }
                        Err(e) => {
                            return Some(Err(e));
                        }
                    }
                }
                Event::Text(text) => {
                    if let Some(snippet) = current.as_mut() {
                        snippet.content.push_str(&text);
                    }
                }
                Event::End(TagEnd::CodeBlock) => {
                    if let Some(snippet) = current.take() {
                        return Some(Ok(snippet));
                    }
                }
                _ => {}
            }
        }
        None
    })
}

fn parse_snippet_info(info: &str) -> Result<Option<(PathBuf, String)>> {
    let mut tokens = info.split_whitespace();
    match tokens.next() {
        Some(SNIPPET_OPERATOR) => {}
        Some(_language) if tokens.next() == Some(SNIPPET_OPERATOR) => {}
        _ => {
            return Ok(None); // Not a sourcebook snippet
        }
    }

    let file = tokens
        .next()
        .context("Invalid snippet: missing file path and section name")?;

    let section = tokens
        .next()
        .context("Invalid snippet: missing section name")?;

    Ok(Some((file.into(), section.into())))
}

fn validate_snippet_file_path(path: &Path) -> Result<PathBuf> {
    let path = path.clean();
    if path.is_absolute() {
        bail!("output path must be relative: {}", path.display());
    }

    if path.components().any(|component| {
        matches!(
            component,
            Component::ParentDir | Component::RootDir | Component::Prefix(_)
        )
    }) {
        bail!("output path escapes out_dir: {}", path.display());
    }

    if !path.components().any(|c| matches!(c, Component::Normal(_))) {
        bail!("output path must name a file");
    }

    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get_snippets(markdown: &str) -> Result<Vec<Snippet>> {
        extract_snippets(markdown).collect()
    }

    #[test]
    fn test_extract_snippets() {
        let markdown = r"
`This is not code`

```rust
Not a sourcebook snippet, no operator
```

```ts -> somedir/somefile.ts some_section
actual code 1
```

```-> no_lang some_section
actual code 2
```

```ts somefile.ts some_section
Not a sourcebook snippet, no operator
```
";
        let snippets = get_snippets(markdown).unwrap();
        assert_eq!(
            snippets,
            vec![
                Snippet {
                    file: PathBuf::from("somedir/somefile.ts"),
                    section: "some_section".to_string(),
                    content: "actual code 1\n".to_string(),
                },
                Snippet {
                    file: PathBuf::from("no_lang"),
                    section: "some_section".to_string(),
                    content: "actual code 2\n".to_string(),
                },
            ]
        );
    }

    #[test]
    fn invalid_snippet_missing_attributes() {
        let missing_both = r"
```ts ->
actual code 1
```
";

        assert_eq!(
            get_snippets(missing_both).unwrap_err().to_string(),
            "Invalid snippet: missing file path and section name"
        );

        let missing_section = r"
```ts -> somefile.ts
actual code 2
```
";

        assert_eq!(
            get_snippets(missing_section).unwrap_err().to_string(),
            "Invalid snippet: missing section name"
        );
    }

    #[test]
    fn snippet_file_cannot_escape_out_dir() {
        let err = Snippet::new(
            &PathBuf::from("../outside.txt"),
            "section".to_string(),
            "content".to_string(),
        )
        .unwrap_err();
        assert_eq!(
            err.to_string(),
            "output path escapes out_dir: ../outside.txt"
        );
    }
}
