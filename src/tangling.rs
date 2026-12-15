use crate::extraction::Snippet;
use anyhow::{Context, Result, bail};
use std::collections::HashMap;
use std::ffi::OsStr;
use std::io::{Seek, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::{fs, io};
use tempfile::TempDir;

const JQ_JSON_COMPOSITION_FILTER: &str = r#"
def compose($left; $right; $path):
  if ($left | type) == "object" and ($right | type) == "object" then
    reduce ($right | keys_unsorted[]) as $key ($left;
      if has($key) then
        .[$key] = compose(.[$key]; $right[$key]; $path + [$key])
      else
        .[$key] = $right[$key]
      end
    )
  elif ($left | type) == "array" and ($right | type) == "array" then
    $left + $right
  else
    error("conflicting JSON fragments at /" + ($path | map(tostring) | join("/")))
  end;

reduce .[] as $fragment ({};
  if ($fragment | type) != "object" then
    error("JSON fragment must be an object")
  else
    compose(.; $fragment; [])
  end
)
"#;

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
                write_json_file_with_jq(&final_path, sections)?;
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

fn write_json_file_with_jq(final_path: &Path, sections: &[Option<PathBuf>]) -> Result<()> {
    write_json_file_with_program(OsStr::new("jq"), final_path, sections)
}

fn write_json_file_with_program(
    program: &OsStr,
    final_path: &Path,
    sections: &[Option<PathBuf>],
) -> Result<()> {
    let mut jq_output = tempfile::tempfile().context("failed to create temporary jq output")?;
    let stdout = jq_output
        .try_clone()
        .context("failed to prepare temporary jq output")?;
    let section_paths: Vec<_> = sections.iter().flatten().collect();

    let child = Command::new(program)
        .args(["--slurp", "--sort-keys", JQ_JSON_COMPOSITION_FILTER, "--"])
        .args(section_paths)
        .stdout(Stdio::from(stdout))
        .stderr(Stdio::piped())
        .spawn()
        .with_context(|| {
            format!(
                "failed to run jq for {} (temporary JSON composition requires jq on PATH)",
                final_path.display()
            )
        })?;
    let output = child.wait_with_output().with_context(|| {
        format!(
            "failed to wait for jq while writing {}",
            final_path.display()
        )
    })?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        bail!(
            "jq failed to compose {}: {}",
            final_path.display(),
            stderr.trim()
        );
    }

    jq_output
        .rewind()
        .context("failed to read temporary jq output")?;
    let mut writer = io::BufWriter::new(
        fs::File::create(final_path)
            .with_context(|| format!("failed to create file: {}", final_path.display()))?,
    );
    io::copy(&mut jq_output, &mut writer)
        .with_context(|| format!("failed to write file: {}", final_path.display()))?;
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
    fn composes_json_objects_and_arrays_in_section_order() {
        let dir = tempfile::tempdir().unwrap();
        let mut tang = tangler();
        tang.entangle(snippet(
            "config.json",
            "c",
            r#"{"roles":{"manager":{"can":["assign"]}},"routes":["POST /tickets"]}"#,
        ))
        .unwrap();
        tang.entangle(snippet(
            "config.json",
            "a",
            r#"{"roles":{"agent":{"can":["read"]}},"routes":["GET /tickets"]}"#,
        ))
        .unwrap();

        tang.write_files(dir.path()).unwrap();

        let content = fs::read_to_string(dir.path().join("config.json")).unwrap();
        assert_eq!(
            content,
            concat!(
                "{\n",
                "  \"roles\": {\n",
                "    \"agent\": {\n",
                "      \"can\": [\n",
                "        \"read\"\n",
                "      ]\n",
                "    },\n",
                "    \"manager\": {\n",
                "      \"can\": [\n",
                "        \"assign\"\n",
                "      ]\n",
                "    }\n",
                "  },\n",
                "  \"routes\": [\n",
                "    \"GET /tickets\",\n",
                "    \"POST /tickets\"\n",
                "  ]\n",
                "}\n"
            )
        );
    }

    #[test]
    fn rejects_conflicting_json_values_without_writing_the_output() {
        let dir = tempfile::tempdir().unwrap();
        let mut tang = tangler();
        tang.entangle(snippet(
            "config.json",
            "a",
            r#"{"policy":{"sla_hours":24}}"#,
        ))
        .unwrap();
        tang.entangle(snippet(
            "config.json",
            "b",
            r#"{"policy":{"sla_hours":48}}"#,
        ))
        .unwrap();

        let error = tang.write_files(dir.path()).unwrap_err();

        assert!(
            error
                .to_string()
                .contains("conflicting JSON fragments at /policy/sla_hours")
        );
        assert!(!dir.path().join("config.json").exists());
    }

    #[test]
    fn rejects_a_json_fragment_that_is_not_an_object() {
        let dir = tempfile::tempdir().unwrap();
        let mut tang = tangler();
        tang.entangle(snippet("config.json", "a", r#"["not", "an", "object"]"#))
            .unwrap();

        let error = tang.write_files(dir.path()).unwrap_err();

        assert!(
            error
                .to_string()
                .contains("JSON fragment must be an object")
        );
        assert!(!dir.path().join("config.json").exists());
    }

    #[test]
    fn reports_when_the_jq_program_cannot_be_started() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("fragment.json");
        fs::write(&input, "{}").unwrap();
        let output = dir.path().join("config.json");
        let sections = vec![Some(input)];

        let error = write_json_file_with_program(
            OsStr::new("sourcebook-test-jq-does-not-exist"),
            &output,
            &sections,
        )
        .unwrap_err();

        assert!(
            error
                .to_string()
                .contains("temporary JSON composition requires jq on PATH")
        );
        assert!(!output.exists());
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
