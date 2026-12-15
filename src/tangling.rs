use crate::extraction::Snippet;
use crate::json_composition;
use anyhow::{Context, Result};
use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::{fs, io};
use tempfile::TempDir;

pub struct Tangler {
    counter: usize,
    section_dir: TempDir,
    sections: HashMap<String, usize>,
    files: HashMap<PathBuf, Vec<Option<PathBuf>>>,
}

impl Tangler {
    pub fn new(sections: Vec<String>) -> Result<Self> {
        let files = HashMap::new();
        let sections = sections
            .into_iter()
            .enumerate()
            .map(|(i, s)| (s, i))
            .collect();
        let section_dir =
            tempfile::tempdir().context("failed to create temporary directory for sections")?;
        Ok(Self {
            counter: 0,
            section_dir,
            sections,
            files,
        })
    }

    pub fn entangle(&mut self, snippet: Snippet) -> Result<()> {
        let (file, section, content) = snippet.into_parts();
        let section_index = self
            .sections
            .get(&section)
            .with_context(|| format!("section not found: {section}"))?;

        let vec = self
            .files
            .entry(file)
            .or_insert_with(|| vec![None; self.sections.len()]);

        let section_file_path = vec[*section_index].get_or_insert_with(|| {
            let name = format!("section_{}.txt", self.counter);
            self.counter += 1;
            self.section_dir.path().join(name)
        });

        append_to_file(section_file_path, &content)?;

        Ok(())
    }

    pub fn write_files(self, out_dir: &Path) -> Result<()> {
        for (path, sections) in &self.files {
            let final_path = out_dir.join(path);
            ensure_parent_dir(&final_path)?;
            if path.extension().is_some_and(|ext| ext == "json") {
                let fragment_paths: Vec<_> =
                    sections.iter().flatten().map(PathBuf::as_path).collect();
                json_composition::write_file(&final_path, &fragment_paths)?;
            } else {
                write_concatenated_file(&final_path, sections)?;
            }
        }
        Ok(())
    }
}

fn write_concatenated_file(final_path: &Path, sections: &[Option<PathBuf>]) -> Result<()> {
    let mut writer = io::BufWriter::new(
        fs::File::create(final_path)
            .with_context(|| format!("failed to create file: {}", final_path.display()))?,
    );
    for section_file_path in sections.iter().flatten() {
        let mut src_file = fs::File::open(section_file_path).with_context(|| {
            format!(
                "failed to open section file: {}",
                section_file_path.display()
            )
        })?;
        io::copy(&mut src_file, &mut writer)?;
    }
    writer
        .flush()
        .with_context(|| format!("failed to write file: {}", final_path.display()))?;
    Ok(())
}

fn append_to_file(path: &PathBuf, content: &str) -> Result<()> {
    let mut file = fs::File::options()
        .append(true)
        .create(true)
        .open(path)
        .with_context(|| format!("failed to open file: {}", path.display()))?;
    file.write_all(content.as_bytes())
        .with_context(|| format!("failed to write to file: {}", path.display()))?;
    Ok(())
}

fn ensure_parent_dir(path: &Path) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create directories for {}", path.display()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orders_snippets_and_sections() {
        let dir = tempfile::tempdir().unwrap();
        let mut tang = tangler();
        tang.entangle(snippet("f1", "c", "B1")).unwrap();
        tang.entangle(snippet("f2", "c", "B1")).unwrap();
        tang.entangle(snippet("f1", "a", "A1")).unwrap();
        tang.entangle(snippet("f2", "a", "A1")).unwrap();

        tang.entangle(snippet("f1", "c", "B2")).unwrap();
        tang.entangle(snippet("f2", "c", "B2")).unwrap();
        tang.entangle(snippet("f1", "a", "A2")).unwrap();
        tang.entangle(snippet("f2", "a", "A2")).unwrap();

        tang.write_files(dir.path()).unwrap();
        let f1_content = fs::read_to_string(dir.path().join("f1")).unwrap();
        let f2_content = fs::read_to_string(dir.path().join("f2")).unwrap();
        assert_eq!(f1_content, "A1A2B1B2");
        assert_eq!(f2_content, "A1A2B1B2");
    }

    #[test]
    fn rejects_an_unknown_section_without_adding_a_file() {
        let _dir = tempfile::tempdir().unwrap();
        let mut tang = tangler();
        let result = tang.entangle(snippet("f1", "unknown", "content"));
        assert!(result.is_err());
        assert!(tang.files.is_empty());
    }

    #[test]
    fn normalizes_equivalent_paths_to_the_same_file() {
        let dir = tempfile::tempdir().unwrap();
        let mut tang = tangler();
        tang.entangle(snippet("f1", "a", "A1")).unwrap();
        tang.entangle(snippet("f1/../f1", "a", "A2")).unwrap();
        tang.write_files(dir.path()).unwrap();
        let f1_content = fs::read_to_string(dir.path().join("f1")).unwrap();
        assert_eq!(f1_content, "A1A2");
    }

    #[test]
    fn sends_json_fragments_to_composition_in_section_order() {
        let dir = tempfile::tempdir().unwrap();
        let mut tang = tangler();
        tang.entangle(snippet(
            "config.json",
            "c",
            r#"{"routes":["POST /tickets"]}"#,
        ))
        .unwrap();
        tang.entangle(snippet(
            "config.json",
            "a",
            r#"{"routes":["GET /tickets"]}"#,
        ))
        .unwrap();

        tang.write_files(dir.path()).unwrap();

        let content = fs::read_to_string(dir.path().join("config.json")).unwrap();
        assert_eq!(
            content,
            concat!(
                "{\n",
                "  \"routes\": [\n",
                "    \"GET /tickets\",\n",
                "    \"POST /tickets\"\n",
                "  ]\n",
                "}\n"
            )
        );
    }

    fn snippet(file: &str, section: &str, content: &str) -> Snippet {
        Snippet::new(
            &PathBuf::from(file),
            section.to_string(),
            content.to_string(),
        )
        .unwrap()
    }

    fn tangler() -> Tangler {
        Tangler::new(vec!["a".to_string(), "b".to_string(), "c".to_string()]).unwrap()
    }
}
