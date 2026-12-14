use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

#[test]
fn correctly_generates_the_demo() {
    let python = find_python3();
    let demo_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("todo-demo");
    let generated_dir = demo_dir.join("generated");
    if generated_dir.exists() {
        fs::remove_dir_all(&generated_dir).unwrap_or_else(|error| {
            panic!(
                "failed to remove existing generated directory {}: {error}",
                generated_dir.display()
            )
        });
    }

    let cleanup = Cleanup(generated_dir.clone());

    let exe_location = env!("CARGO_BIN_EXE_sourcebook");
    let status = Command::new(exe_location)
        .current_dir(demo_dir)
        .status()
        .expect("failed to run sourcebook in todo-demo");

    assert!(status.success(), "sourcebook failed with status {status}");
    assert!(
        generated_dir.is_dir(),
        "sourcebook did not create {}",
        generated_dir.display()
    );

    let unit_test_status = Command::new(python)
        .args(["-m", "unittest", "discover", "-s", "tests"])
        .current_dir(&generated_dir)
        .status()
        .expect("failed to run the generated Python tests");

    assert!(
        unit_test_status.success(),
        "generated Python tests failed with status {unit_test_status}"
    );

    drop(cleanup);
    assert!(
        !generated_dir.exists(),
        "failed to remove generated directory {}",
        generated_dir.display()
    );
}

fn find_python3() -> OsString {
    if let Some(command) = std::env::var_os("SOURCEBOOK_TEST_PYTHON") {
        return match is_python3(&command) {
            Ok(true) => command,
            Ok(false) => panic!(
                "SOURCEBOOK_TEST_PYTHON={} does not invoke Python 3",
                command.to_string_lossy()
            ),
            Err(error) => panic!(
                "failed to run SOURCEBOOK_TEST_PYTHON={}: {error}",
                command.to_string_lossy()
            ),
        };
    }

    for command in ["python3", "python"].map(OsStr::new) {
        if is_python3(command).unwrap_or(false) {
            return command.into();
        }
    }

    panic!(
        "Python 3 was not found; install it or set SOURCEBOOK_TEST_PYTHON to the interpreter path"
    );
}

fn is_python3(command: &OsStr) -> std::io::Result<bool> {
    Command::new(command)
        .args([
            "-c",
            "import platform; assert platform.python_version_tuple()[0] == '3'",
        ])
        .status()
        .map(|status| status.success())
}

struct Cleanup(PathBuf);

impl Drop for Cleanup {
    fn drop(&mut self) {
        if self.0.exists() {
            let removal = fs::remove_dir_all(&self.0);
            if removal.is_err() {
                eprintln!("Cannot remove generated directory at {}", self.0.display());
            }
        }
    }
}
