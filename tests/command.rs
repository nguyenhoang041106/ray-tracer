use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

fn run(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ray-tracer"))
        .args(arguments)
        .output()
        .unwrap()
}

fn error(output: &Output) -> String {
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    String::from_utf8(output.stderr.clone()).unwrap()
}

fn temporary(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name)
}

#[test]
fn it_writes_a_png() {
    let path = temporary("written.png");
    let _ = fs::remove_file(&path);
    let output = run(&[path.to_str().unwrap(), "1"]);
    assert!(output.status.success());
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("written.png")
    );
    let file = fs::read(&path).unwrap();
    assert!(file.starts_with(b"\x89PNG"));
    // 960 by 540
    assert_eq!(file[16..24], [0, 0, 3, 192, 0, 0, 2, 28]);
}

#[test]
fn without_a_file_name_it_says_how_to_use_it() {
    assert!(error(&run(&[])).contains("Usage: ray-tracer"));
    assert!(error(&run(&["a.png", "1", "2"])).contains("Usage: ray-tracer"));
}

#[test]
fn rays_per_pixel_must_be_a_number_above_zero() {
    for wrong in ["0", "-3", "many", "1.5", ""] {
        let message = error(&run(&["picture.png", wrong]));
        assert!(message.contains("rays per pixel"), "{message}");
    }
}

#[test]
fn an_unknown_format_is_refused() {
    assert!(error(&run(&["picture.jpg"])).contains(".png or .ppm"));
}

#[test]
fn a_folder_that_does_not_exist_is_named() {
    let path = temporary("missing-folder/picture.png");
    let message = error(&run(&[path.to_str().unwrap(), "1"]));
    assert!(message.contains("missing-folder"), "{message}");
}
