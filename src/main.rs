mod config;
mod extraction;
mod json_composition;
mod tangling;

use anyhow::Result;
use clap::Parser;
use config::{Config, load_config};
use ignore::WalkBuilder;
use ignore::overrides::OverrideBuilder;
use std::{
    fs, io,
    path::{Path, PathBuf},
};
use tangling::Tangler;

#[derive(Parser, Debug, Clone, PartialEq, Eq, Hash)]
#[command(version, about, long_about = None)]
struct Cli {
    /// Path to a configuration file. If omitted, Sourcebook reads
    /// `./sourcebook.toml` when it exists and otherwise uses defaults. An
    /// explicitly specified file must exist.
    #[arg(long, value_name = "PATH")]
    config: Option<PathBuf>,
}

fn main() -> Result<()> {
    let args = Cli::parse();
    let cwd = std::env::current_dir()?;
    let config = load_config(&cwd, args.config.as_deref(), read_file)?;
    let Config {
        root_dir,
        files,
        out_dir,
        sections,
    } = config;

    let files = list_files(&files, &root_dir)?;

    let mut tangler = Tangler::new(sections)?;
    for file in files {
        let text = read_file(&file)?;
        let snippets = extraction::extract_snippets(&text);
        for snippet in snippets {
            tangler.entangle(snippet?)?;
        }
    }

    tangler.write_files(&out_dir)?;

    Ok(())
}

fn read_file(path: &Path) -> io::Result<String> {
    fs::read_to_string(path)
}

fn list_files(files: &[String], root_dir: &Path) -> Result<Vec<PathBuf>> {
    if files.is_empty() {
        return Ok(vec![]);
    }

    let mut overrides = OverrideBuilder::new(root_dir);
    for pattern in files {
        overrides.add(pattern)?;
    }
    let overrides = overrides.build()?;
    // If all that was provided are negative patterns, that begin with `!`, then there are no files to include.
    if overrides.num_whitelists() == 0 {
        return Ok(vec![]);
    }

    let mut walker = WalkBuilder::new(root_dir);
    walker
        // Do not implicitly respect hidden files, .gitignore, global Git
        // exclusions, .ignore files, or parent ignore files.
        .standard_filters(false)
        .follow_links(false)
        .overrides(overrides);

    let mut files = Vec::new();
    for entry in walker.build() {
        let entry = entry?;
        if !entry.file_type().is_some_and(|kind| kind.is_file()) {
            continue;
        }

        files.push(entry.path().to_owned());
    }
    files.sort();
    Ok(files)
}
