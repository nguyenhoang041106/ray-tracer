use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

const SMALL: &str = "picture\n    size 8 6\n    rays 2\nmaterial grey matt\n    color 0.5 0.5 0.5\n\
                     sphere\n    center 0 0 -2\n    radius 0.5\n    material grey\n";

fn run(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ray-tracer"))
        .args(arguments)
        .output()
        .unwrap()
}

/// What the program says when it gives up. Nothing may be drawn before that.
fn error(output: &Output) -> String {
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    String::from_utf8(output.stderr.clone()).unwrap()
}

/// An empty folder for one test.
fn folder(name: &str) -> PathBuf {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    path
}

/// A folder with a scene, and the names of the scene and of a picture there.
fn prepare(name: &str, scene: &str) -> (String, String) {
    let folder = folder(name);
    let (text, picture) = (folder.join("scene.txt"), folder.join("picture.png"));
    fs::write(&text, scene).unwrap();
    let name = |path: PathBuf| path.to_str().unwrap().to_string();
    (name(text), name(picture))
}

#[test]
fn it_draws_a_scene() {
    let (scene, picture) = prepare("draws", SMALL);
    let output = run(&[&scene, &picture]);
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    let said = String::from_utf8(output.stdout).unwrap();
    for part in ["scene.txt", "8 by 6", "2 rays", "picture.png", "seconds"] {
        assert!(said.contains(part), "{part} is not in {said}");
    }
    let file = fs::read(&picture).unwrap();
    assert!(file.starts_with(b"\x89PNG"));
    assert_eq!(file[16..24], [0, 0, 0, 8, 0, 0, 0, 6]);
}

#[test]
fn the_rays_of_the_scene_can_be_replaced() {
    let (scene, picture) = prepare("rays", SMALL);
    let mut files = Vec::new();
    for rays in [&[][..], &["2"], &["3"]] {
        let mut arguments = vec![scene.as_str(), &picture];
        arguments.extend(rays);
        assert!(run(&arguments).status.success());
        files.push(fs::read(&picture).unwrap());
    }
    assert!(files[0] == files[1]);
    assert!(files[0] != files[2]);
}

#[test]
fn pictures_in_the_scene_are_found_from_anywhere() {
    let text = "picture\n    size 8 6\n    rays 1\nmaterial photo matt\n    \
                color picture \"photo.ppm\"\nsphere\n    center 0 0 -2\n    radius 0.5\n    material photo\n";
    let (scene, picture) = prepare("photo", text);
    let photo = PathBuf::from(&scene).with_file_name("photo.ppm");
    fs::write(photo, b"P6 1 1 255\n\xff\x00\x00").unwrap();
    assert!(run(&[&scene, &picture]).status.success());
}

#[test]
fn a_wrong_number_of_arguments_explains_the_use() {
    for arguments in [&[][..], &["a.txt"], &["a.txt", "b.png", "1", "2"]] {
        assert!(error(&run(arguments)).contains("Usage: ray-tracer"));
    }
}

#[test]
fn rays_per_pixel_must_be_a_number_above_zero() {
    let (scene, picture) = prepare("numbers", SMALL);
    for wrong in ["0", "-3", "many", "1.5", ""] {
        let message = error(&run(&[&scene, &picture, wrong]));
        assert!(message.contains("rays per pixel"), "{message}");
    }
}

#[test]
fn a_mistake_in_the_scene_is_named_with_its_place() {
    let (scene, picture) = prepare("mistake", "\nball\n    radius 1\n");
    let message = error(&run(&[&scene, &picture]));
    assert!(message.contains("scene.txt, line 2: \"ball\""), "{message}");
}

#[test]
fn a_scene_that_can_not_be_read_is_named() {
    let (scene, picture) = prepare("unreadable", SMALL);
    let message = error(&run(&[&format!("{scene}.old"), &picture]));
    assert!(message.contains("scene.txt.old"), "{message}");

    fs::write(&scene, b"// caf\xe9\n").unwrap();
    let message = error(&run(&[&scene, &picture]));
    assert!(
        message.contains("scene.txt is not a text file"),
        "{message}"
    );
}

/// All this must be known before the work, which can take hours, and not
/// after it.
#[test]
fn a_picture_that_can_not_be_written_is_refused_first() {
    let (scene, picture) = prepare("refused", SMALL);
    let jpeg = picture.replace(".png", ".jpg");
    assert!(error(&run(&[&scene, &jpeg])).contains(".png or .ppm"));

    let missing = picture.replace("picture.png", "missing/picture.png");
    let message = error(&run(&[&scene, &missing]));
    assert!(message.contains("no folder"), "{message}");
    assert!(message.contains("missing"), "{message}");

    fs::create_dir(&picture).unwrap();
    let message = error(&run(&[&scene, &picture]));
    assert!(message.contains("is a folder"), "{message}");
}

#[test]
fn a_picture_can_go_into_the_present_folder() {
    let (scene, picture) = prepare("present", SMALL);
    let output = Command::new(env!("CARGO_BIN_EXE_ray-tracer"))
        .args(["scene.txt", "picture.png"])
        .current_dir(PathBuf::from(&scene).parent().unwrap())
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(fs::exists(picture).unwrap());
}
