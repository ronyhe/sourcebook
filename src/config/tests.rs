use super::*;

fn read_at(
    expected_path: impl Into<PathBuf>,
    contents: impl Into<String>,
) -> impl FnOnce(&Path) -> std::io::Result<String> {
    let expected_path = expected_path.into();
    let contents = contents.into();

    move |path| {
        assert_eq!(path, expected_path);
        Ok(contents)
    }
}

fn fail_at(
    expected_path: impl Into<PathBuf>,
    error_kind: ErrorKind,
) -> impl FnOnce(&Path) -> std::io::Result<String> {
    let expected_path = expected_path.into();

    move |path| {
        assert_eq!(path, expected_path);
        Err(error_kind.into())
    }
}

fn assert_config(
    config: &Config,
    root_dir: &str,
    files: &[&str],
    out_dir: &str,
    sections: &[&str],
) {
    assert_eq!(config.root_dir, Path::new(root_dir));
    assert_eq!(
        config.files.iter().map(String::as_str).collect::<Vec<_>>(),
        files
    );
    assert_eq!(config.out_dir, Path::new(out_dir));
    assert_eq!(config.sections, sections);
}

#[test]
fn missing_implicit_config_uses_defaults() -> Result<()> {
    let config = load_config(
        Path::new("project"),
        None,
        fail_at("project/sourcebook.toml", ErrorKind::NotFound),
    )?;

    assert_config(
        &config,
        "project/.",
        &["**/*.sb.md"],
        "project/out",
        &["prologue", "declarations", "body", "epilogue"],
    );

    Ok(())
}

#[test]
fn existing_implicit_config_is_loaded() -> Result<()> {
    let config = load_config(
        Path::new("project"),
        None,
        read_at(
            "project/sourcebook.toml",
            r#"
                out_dir = "generated"
            "#,
        ),
    )?;

    assert_config(
        &config,
        "project/.",
        &["**/*.sb.md"],
        "project/generated",
        &["prologue", "declarations", "body", "epilogue"],
    );

    Ok(())
}

#[test]
fn configured_sections_replace_defaults_and_preserve_order() -> Result<()> {
    let config = load_config(
        Path::new("project"),
        None,
        read_at(
            "project/sourcebook.toml",
            r#"
                sections = ["header", "imports", "implementation", "footer"]
            "#,
        ),
    )?;

    assert_config(
        &config,
        "project/.",
        &["**/*.sb.md"],
        "project/out",
        &["header", "imports", "implementation", "footer"],
    );

    Ok(())
}

#[test]
fn explicit_config_is_loaded() -> Result<()> {
    let config = load_config(
        Path::new("project"),
        Some(Path::new("config/custom.toml")),
        read_at(
            "project/config/custom.toml",
            r#"
                out_dir = "output"
            "#,
        ),
    )?;

    assert_config(
        &config,
        "project/config/.",
        &["**/*.sb.md"],
        "project/config/output",
        &["prologue", "declarations", "body", "epilogue"],
    );

    Ok(())
}

#[test]
fn absolute_paths_remain_absolute() -> Result<()> {
    let cwd = std::env::current_dir()?.canonicalize()?;
    let root_dir = cwd.join("absolute-root");
    let out_dir = cwd.join("absolute-out");
    assert!(root_dir.is_absolute());
    assert!(out_dir.is_absolute());
    let contents = format!(
        r"
            root_dir = '{}'
            out_dir = '{}'
        ",
        root_dir.display(),
        out_dir.display(),
    );

    let config = load_config(&cwd, None, read_at(cwd.join(DEFAULT_CONFIG_PATH), contents))?;

    assert_eq!(config.root_dir, root_dir);
    assert_eq!(config.out_dir, out_dir);

    Ok(())
}

#[test]
fn missing_explicit_config_returns_error() {
    use std::io::Error as IoError;

    let error = load_config(
        Path::new("project"),
        Some(Path::new("missing.toml")),
        fail_at("project/missing.toml", ErrorKind::NotFound),
    )
    .unwrap_err();

    assert_eq!(
        error.downcast_ref().map(IoError::kind),
        Some(ErrorKind::NotFound)
    );
    assert_eq!(
        error.to_string(),
        "Failed to read configuration file project/missing.toml"
    );
}

#[test]
fn malformed_config_returns_error() {
    let error = load_config(
        Path::new("project"),
        None,
        read_at(
            "project/sourcebook.toml",
            r"
                root_dir = [
            ",
        ),
    )
    .unwrap_err();

    assert!(error.downcast_ref::<toml::de::Error>().is_some());
    assert_eq!(
        error.to_string(),
        "Failed to parse configuration file project/sourcebook.toml"
    );
}

#[test]
fn unknown_fields_return_error() {
    let error = load_config(
        Path::new("project"),
        None,
        read_at(
            "project/sourcebook.toml",
            r#"
                root_diir = "source"
            "#,
        ),
    )
    .unwrap_err();

    assert!(error.downcast_ref::<toml::de::Error>().is_some());
}
