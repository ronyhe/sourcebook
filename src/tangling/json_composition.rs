//! Temporary jq-backed JSON composition.

use anyhow::{Context, Result, bail};
use std::io::{Seek, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::{fs, io};

const FILTER: &str = include_str!("json_composition.jq");

pub fn write_file(final_path: &Path, fragment_paths: &[&Path]) -> Result<()> {
    let mut jq_output = tempfile::tempfile().context("failed to create temporary jq output")?;
    let stdout = jq_output
        .try_clone()
        .context("failed to prepare temporary jq output")?;

    let child = Command::new("jq")
        .args(["--slurp", "--sort-keys", FILTER, "--"])
        .args(fragment_paths)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn composes_objects_and_arrays_in_input_order() {
        let dir = tempfile::tempdir().unwrap();
        let first = write_fragment(
            dir.path(),
            "first.json",
            r#"{"roles":{"agent":{"can":["read"]}},"routes":["GET /tickets"]}"#,
        );
        let second = write_fragment(
            dir.path(),
            "second.json",
            r#"{"roles":{"manager":{"can":["assign"]}},"routes":["POST /tickets"]}"#,
        );
        let output = dir.path().join("config.json");

        write_file(&output, &[first.as_path(), second.as_path()]).unwrap();

        let content = fs::read_to_string(output).unwrap();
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
    fn rejects_conflicting_values_without_writing_the_output() {
        let dir = tempfile::tempdir().unwrap();
        let first = write_fragment(dir.path(), "first.json", r#"{"policy":{"sla_hours":24}}"#);
        let second = write_fragment(dir.path(), "second.json", r#"{"policy":{"sla_hours":48}}"#);
        let output = dir.path().join("config.json");

        let error = write_file(&output, &[first.as_path(), second.as_path()]).unwrap_err();

        assert!(
            error
                .to_string()
                .contains("conflicting JSON fragments at /policy/sla_hours")
        );
        assert!(!output.exists());
    }

    #[test]
    fn rejects_a_fragment_that_is_not_an_object() {
        let dir = tempfile::tempdir().unwrap();
        let fragment = write_fragment(dir.path(), "fragment.json", r#"["not", "an", "object"]"#);
        let output = dir.path().join("config.json");

        let error = write_file(&output, &[fragment.as_path()]).unwrap_err();

        assert!(
            error
                .to_string()
                .contains("JSON fragment must be an object")
        );
        assert!(!output.exists());
    }

    #[test]
    fn rejects_invalid_json_without_writing_the_output() {
        let dir = tempfile::tempdir().unwrap();
        let fragment = write_fragment(dir.path(), "fragment.json", "{invalid JSON}");
        let output = dir.path().join("config.json");

        let error = write_file(&output, &[fragment.as_path()]).unwrap_err();

        assert!(error.to_string().contains("jq failed to compose"));
        assert!(!output.exists());
    }

    fn write_fragment(dir: &Path, name: &str, content: &str) -> std::path::PathBuf {
        let path = dir.join(name);
        fs::write(&path, content).unwrap();
        path
    }
}
