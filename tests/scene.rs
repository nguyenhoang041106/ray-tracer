use ray_tracer::camera::View;
use ray_tracer::image::Image;
use ray_tracer::material::Material;
use ray_tracer::object::Object;
use ray_tracer::picture::Picture;
use ray_tracer::png;
use ray_tracer::ray::Ray;
use ray_tracer::rng::Rng;
use ray_tracer::scene::Scene;
use ray_tracer::shapes::{Block, Cone, Plane, Quad, Shape, Sphere, Triangle};
use ray_tracer::srgb;
use ray_tracer::texture::Texture;
use ray_tracer::vec3::{Color, Vec3};
use ray_tracer::world::Sky;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

fn v(x: f64, y: f64, z: f64) -> Vec3 {
    Vec3::new(x, y, z)
}

fn read(text: &str) -> Result<Scene, String> {
    Scene::read(text, Path::new(env!("CARGO_TARGET_TMPDIR")))
}

fn good(text: &str) -> Scene {
    read(text).unwrap_or_else(|error| panic!("{error}\nin\n{text}"))
}

/// What a scene consists of, if it is a material named "it" and one thing.
fn only_object(text: &str) -> Object {
    let scene = good(text);
    assert_eq!(scene.objects.len(), 1);
    scene.objects[0].clone()
}

#[test]
fn an_empty_scene_has_the_usual_settings() {
    for text in ["", "\n\n  \n", "// only a comment\n    // and another\n"] {
        let scene = good(text);
        assert!(scene.objects.is_empty());
        assert_eq!(scene.view, View::default());
        assert_eq!(scene.sky, Sky::default());
        let settings = scene.settings;
        assert_eq!((settings.width, settings.height), (960, 540));
        assert_eq!((settings.samples, settings.bounces), (100, 50));
        assert_eq!(settings.seed, 1);
    }
}

#[test]
fn settings_camera_and_sky_can_be_set() {
    let scene = good(
        "
picture                 // how large and how fine
    size 320 200
    rays 7
    bounces 3
    seed 18446744073709551615
camera
\tfrom 1 2 3
\tto -4 .5 6e-1
\tup 0 0 1
\tview 35.5
\tlens 0.25
\tfocus 8
sky
    below 0.1 0.2 0.3
    above 4 5 6
",
    );
    let settings = scene.settings;
    assert_eq!((settings.width, settings.height), (320, 200));
    assert_eq!((settings.samples, settings.bounces), (7, 3));
    assert_eq!(settings.seed, u64::MAX);
    let view = View {
        from: v(1.0, 2.0, 3.0),
        to: v(-4.0, 0.5, 0.6),
        up: v(0.0, 0.0, 1.0),
        vertical_fov: 35.5,
        lens_radius: 0.25,
        focus_distance: 8.0,
    };
    assert_eq!(scene.view, view);
    let sky = Sky {
        below: v(0.1, 0.2, 0.3),
        // A sky may be brighter than white.
        above: v(4.0, 5.0, 6.0),
    };
    assert_eq!(scene.sky, sky);
}

#[test]
fn without_a_focus_the_camera_is_sharp_at_what_it_looks_at() {
    let scene = good("camera\n    from 0 0 5\n    to 0 3 1\n    lens 1");
    assert_eq!(scene.view.focus_distance, 5.0);
    assert_eq!(scene.view.lens_radius, 1.0);
}

#[test]
fn every_material_can_be_used() {
    for (text, expected) in [
        (
            "matt\n    color 0.9 0.5 0.1",
            Material::matt(v(0.9, 0.5, 0.1)),
        ),
        (
            "metal\n    color 1 1 0\n    roughness 0.3",
            Material::metal(v(1.0, 1.0, 0.0), 0.3),
        ),
        (
            "metal\n    color 1 1 0",
            Material::metal(v(1.0, 1.0, 0.0), 0.0),
        ),
        ("glass", Material::glass(1.5)),
        ("glass\n    index 2.4", Material::glass(2.4)),
        (
            "light\n    color 20 30 0",
            Material::light(v(20.0, 30.0, 0.0)),
        ),
    ] {
        let text = format!("material it {text}\nsphere\n    radius 1\n    material it\n");
        assert_eq!(only_object(&text).material, expected, "{text}");
    }
}

fn color(text: &str) -> Texture {
    let text = format!(
        "material it matt
    color {text}
sphere
    radius 1
    material it"
    );
    match only_object(&text).material {
        Material::Matt { color } => color,
        other => panic!("{other:?}"),
    }
}

#[test]
fn colours_can_be_written_as_on_the_web() {
    let light = srgb::to_light;
    let expected = v(light(0xff), light(0x80), light(0x0a));
    assert_eq!(color("#ff800a"), Texture::Plain(expected));
    assert_eq!(color("#FF800A"), Texture::Plain(expected));
}

#[test]
fn every_texture_can_be_used() {
    let (red, gray) = (v(1.0, 0.0, 0.0), v(0.5, 0.5, 0.5));
    assert_eq!(
        color("checks 1 0 0 0.5 0.5 0.5 2"),
        Texture::checks(red, gray, 2.0)
    );
    assert_eq!(
        color("checks #ff0000 0.5 0.5 0.5 2"),
        Texture::checks(red, gray, 2.0)
    );
    assert_eq!(
        color("marble 0.5 0.5 0.5 #ff0000 0.25"),
        Texture::marble(gray, red, 0.25)
    );

    let image = Image::from_fn(3, 2, 1, |x, y| v(x as f64 / 2.0, y as f64, 0.0));
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let name = "a picture// of nothing.png";
    fs::create_dir_all(folder.join("a picture")).unwrap();
    fs::write(folder.join(name), png::encode(&image)).unwrap();
    let picture = Arc::new(Picture::read(&png::encode(&image)).unwrap());
    assert_eq!(
        color(&format!("picture \"{name}\"")),
        Texture::picture(picture.clone(), 1.0, 1.0)
    );
    assert_eq!(
        color(&format!("picture \"{name}\" 4 2.5 // smaller")),
        Texture::picture(picture, 4.0, 2.5)
    );
}

#[test]
fn a_picture_that_is_used_twice_is_read_once() {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let image = Image::from_fn(1, 1, 1, |_, _| Color::ZERO);
    fs::write(folder.join("once.png"), png::encode(&image)).unwrap();
    let scene = good(
        "
material one matt
    color picture once.png
material other metal
    color picture once.png 2 2
sphere
    radius 1
    material one
sphere
    radius 2
    material other",
    );
    let textures = [0, 1].map(|i| match &scene.objects[i].material {
        Material::Matt {
            color: Texture::Picture { picture, .. },
        }
        | Material::Metal {
            color: Texture::Picture { picture, .. },
            ..
        } => picture.clone(),
        other => panic!("{other:?}"),
    });
    assert!(Arc::ptr_eq(&textures[0], &textures[1]));
}

#[test]
fn every_shape_can_be_used() {
    let (a, b, c) = (v(1.0, 2.0, 3.0), v(4.0, 0.0, 0.0), v(0.0, 5.0, -1.0));
    let y = v(0.0, 1.0, 0.0);
    let shapes: [(&str, Shape); 12] = [
        (
            "sphere\n center 1 2 3\n radius 4",
            Sphere::new(a, 4.0).into(),
        ),
        ("sphere\n radius 4", Sphere::new(Vec3::ZERO, 4.0).into()),
        ("plane\n point 1 2 3\n out 0 5 -1", Plane::new(a, c).into()),
        ("plane", Plane::new(Vec3::ZERO, y).into()),
        (
            "quad\n corner 1 2 3\n right 4 0 0\n up 0 5 -1",
            Quad::new(a, b, c).into(),
        ),
        (
            "triangle\n a 1 2 3\n b 4 0 0\n c 0 5 -1",
            Triangle::new(a, b, c).into(),
        ),
        (
            "block\n center 1 2 3\n size 4 5 6",
            Block::new(a, v(4.0, 5.0, 6.0)).into(),
        ),
        (
            "block\n center 1 2 3\n size 4 5 6\n turn 0 1 0 28\n turn 1 0 1 -5",
            Block::new(a, v(4.0, 5.0, 6.0))
                .turned(y, 28.0)
                .turned(v(1.0, 0.0, 1.0), -5.0)
                .into(),
        ),
        (
            "cylinder\n bottom 1 2 3\n top 4 0 0\n radius 2",
            Cone::cylinder(a, b, 2.0).into(),
        ),
        (
            "cone\n bottom 1 2 3\n top 4 0 0\n radius 2",
            Cone::new(a, b, 2.0, 0.0).into(),
        ),
        (
            "cone\n bottom 1 2 3\n top 4 0 0\n radius 2\n top_radius 3",
            Cone::new(a, b, 2.0, 3.0).into(),
        ),
        (
            "cone\n bottom 1 2 3\n top 4 0 0\n radius 0\n top_radius 3",
            Cone::new(a, b, 0.0, 3.0).into(),
        ),
    ];
    for (text, expected) in shapes {
        let text = format!("{text}\n material it\nmaterial it glass");
        assert_eq!(only_object(&text).shape, expected, "{text}");
    }
}

#[test]
fn things_keep_their_order_and_make_a_world() {
    let scene = good(
        "
sky
    below 0 0 0
    above 0 0 0
material red matt
    color 1 0 0
material lamp light
    color 5 5 5
sphere
    center 0 0 -5
    radius 1
    material red
sphere
    center 0 0 -9
    radius 1
    material lamp
",
    );
    assert_eq!(scene.objects.len(), 2);
    let world = scene.world();
    let ray = Ray::new(Vec3::ZERO, v(0.0, 0.0, -1.0));
    let hit = world.hit(ray, 0.0, f64::INFINITY).unwrap();
    assert_eq!(hit.t, 4.0);
    assert_eq!(hit.object, &scene.objects[0]);
    assert_eq!(world.sky.light(ray), Color::ZERO);
}

#[test]
fn mistakes_are_named_with_their_line() {
    let ball = |line: &str| format!("material it glass\nsphere\n    {line}\n    material it\n");
    let matt = |line: &str| format!("material it matt\n    {line}\n");
    let of = |shape: &str| format!("material it glass\n{shape}\n material it");
    for (text, line, reason) in [
        // What there is to write.
        ("ball\n    radius 1".into(), 1, "\"ball\""),
        ("ball\n    radius 1".into(), 1, "sphere"),
        ("\n\n    radius 1".into(), 3, "belongs to nothing"),
        (ball("radios 1"), 3, "\"radios\""),
        (ball("radios 1"), 3, "center, radius, material"),
        (ball("radius 1\n    radius 2"), 4, "twice"),
        ("sphere red\n    radius 1".into(), 1, "\"red\""),
        ("camera\n\ncamera".into(), 3, "second"),
        ("sky\nsky".into(), 2, "second"),
        ("picture\npicture".into(), 2, "second"),
        // Numbers.
        (ball("radius"), 3, "1 number"),
        (ball("radius one"), 3, "\"one\""),
        (ball("radius 1 2"), 3, "\"2\""),
        (ball("radius NaN"), 3, "\"NaN\""),
        (ball("radius inf"), 3, "\"inf\""),
        (ball("radius 1,5"), 3, "\"1,5\""),
        (ball("radius 1e10"), 3, "1e10"),
        (ball("radius 1e-10"), 3, "1e-10"),
        (ball("radius 1\n    center 1 2"), 4, "3 numbers"),
        (ball("radius 1\n    center"), 4, "3 numbers"),
        (ball("radius 1\n    center 1"), 4, "3 numbers"),
        (
            of("cone\n bottom 0 0 0\n top 0 1 0\n radius"),
            5,
            "1 number",
        ),
        (
            "material it metal\n color 1 1 1\n roughness".into(),
            3,
            "1 number",
        ),
        (matt("color marble #000000 #ffffff"), 2, "1 number"),
        (matt("color 1 1"), 2, "a colour is 3 numbers"),
        (of("block\n size 1"), 3, "3 numbers"),
        (of("block\n size"), 3, "3 numbers"),
        (of("block\n size 1 1"), 3, "3 numbers"),
        (of("block\n size 1 1 1\n turn 0 1 0"), 4, "1 number"),
        ("camera\n    view".into(), 2, "1 number"),
        ("material it glass\n    index".into(), 2, "1 number"),
        (ball("radius 1.1e9"), 3, "1e9 is the most"),
        (ball("radius 0.9e-9"), 3, "1e-9 is the least"),
        (ball("radius 0.9e-9"), 3, "too close to 0"),
        (ball("radius 0"), 3, "above 0"),
        (ball("radius -1"), 3, "above 0"),
        // Settings.
        ("picture\n    size 100".into(), 2, "whole number"),
        (
            "picture\n    size 0 100".into(),
            2,
            "the width and the height must be above 0",
        ),
        (
            "picture\n    size 100 0".into(),
            2,
            "the width and the height must be above 0",
        ),
        ("picture\n    size 1 100000001".into(), 2, "too large"),
        ("picture\n    size 100000001 1".into(), 2, "too large"),
        ("picture\n    size 1.5 100".into(), 2, "\"1.5\""),
        ("picture\n    size 20000 20000".into(), 2, "too large"),
        ("picture\n    rays 0".into(), 2, "above 0"),
        ("picture\n    rays 5000000000".into(), 2, "\"5000000000\""),
        ("picture\n    bounces -1".into(), 2, "\"-1\""),
        ("camera\n    to 0 0 0".into(), 1, "different places"),
        (
            "camera\n    from 1 2 3\n    to 1 2 3".into(),
            1,
            "different places",
        ),
        ("camera\n    up 0 0 1".into(), 1, "up"),
        ("camera\n    up 0 0 0".into(), 1, "up"),
        ("camera\n    view 0".into(), 1, "180"),
        ("camera\n    view 180".into(), 1, "180"),
        ("camera\n    lens -1".into(), 1, "lens"),
        ("camera\n    focus 0".into(), 1, "focus"),
        ("sky\n    below 1 -1 1".into(), 2, "0 or more"),
        // Materials.
        ("material".into(), 1, "name"),
        ("material it".into(), 1, "matt, metal, glass or light"),
        ("material it wood".into(), 1, "\"wood\""),
        ("material it glass 5".into(), 1, "\"5\""),
        ("material it matt".into(), 1, "color"),
        ("material it glass\nmaterial it glass".into(), 2, "\"it\""),
        (matt("color"), 2, "colour"),
        (matt("color 1 1 1.1"), 2, "from 0 to 1"),
        (matt("color -0.1 1 1"), 2, "from 0 to 1"),
        (matt("color #12345"), 2, "\"#12345\""),
        (matt("color #12345g"), 2, "\"#12345g\""),
        (matt("color #12é45"), 2, "\"#12é45\""),
        (matt("color red"), 2, "\"red\""),
        (matt("color 1 1 1 1"), 2, "\"1\""),
        (matt("color checks 1 1 1"), 2, "colour"),
        (matt("color checks #000000 #ffffff"), 2, "1 number"),
        (matt("color checks #000000 #ffffff 0"), 2, "above 0"),
        (matt("color marble #000000 #ffffff -1"), 2, "above 0"),
        (matt("color picture"), 2, "file"),
        (matt("color picture \"half"), 2, "quote"),
        (matt("color picture not-there.png"), 2, "not-there.png"),
        (matt("color picture not-a-picture.png"), 2, "neither"),
        (matt("color picture tiny.png 0 1"), 2, "above 0"),
        (matt("color picture tiny.png 1"), 2, "2 numbers"),
        (
            "material it metal\n    color 1 1 1\n    roughness 2".into(),
            3,
            "from 0 to 1",
        ),
        ("material it glass\n    index 0".into(), 2, "above 0"),
        ("material it light\n    color -1 0 0".into(), 2, "0 or more"),
        ("material it light\n    color 0 -1 0".into(), 2, "0 or more"),
        ("material it light\n    color 0 0 -1".into(), 2, "0 or more"),
        (
            "material it light\n    color checks 1 1 1 1 1 1 1".into(),
            2,
            "\"checks\"",
        ),
        // Things.
        ("sphere\n    radius 1".into(), 1, "material"),
        ("sphere\n    material it".into(), 1, "radius"),
        ("sphere\n    radius 1\n    material it".into(), 3, "\"it\""),
        (
            "material a glass\nmaterial b glass\nsphere\n    radius 1\n    material it".into(),
            5,
            "a, b",
        ),
        (of("plane\n out 0 0 0"), 3, "0 0 0"),
        (
            of("quad\n corner 0 0 0\n right 1 2 0\n up 2 4 0"),
            2,
            "in line",
        ),
        (of("quad\n corner 0 0 0\n right 1 2 0"), 2, "up"),
        (of("triangle\n a 0 0 0\n b 1 1 1\n c 2 2 2"), 2, "in line"),
        (of("triangle\n a 0 0 0\n b 0 0 0\n c 2 2 2"), 2, "in line"),
        (of("triangle\n a 0 1 0\n b 1 1 0\n c 5 1 0"), 2, "in line"),
        (of("block\n center 0 0 0\n size 1 0 1"), 4, "above 0"),
        (
            of("block\n center 0 0 0\n size 1 1 1\n turn 0 0 0 9"),
            5,
            "0 0 0",
        ),
        (
            of("cylinder\n bottom 1 1 1\n top 1 1 1\n radius 1"),
            2,
            "same place",
        ),
        (
            of("cylinder\n bottom 1 1 1\n top 1 2 1\n radius 0"),
            5,
            "above 0",
        ),
        (
            of("cone\n bottom 1 1 1\n top 1 2 1\n radius 0"),
            2,
            "above 0",
        ),
        (
            of("cone\n bottom 1 1 1\n top 1 2 1\n radius -1"),
            5,
            "0 or more",
        ),
    ] {
        let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
        fs::write(folder.join("not-a-picture.png"), "hello").unwrap();
        let tiny = Image::from_fn(1, 1, 1, |_, _| Color::ZERO);
        fs::write(folder.join("tiny.png"), png::encode(&tiny)).unwrap();
        let text: String = text;
        let error = match read(&text) {
            Ok(_) => panic!("this was accepted, but {reason}:\n{text}"),
            Err(error) => error,
        };
        assert!(
            error.starts_with(&format!("line {line}: ")) && error.contains(reason),
            "{error}\nis not about line {line} and {reason} in\n{text}"
        );
    }
}

/// Whatever stands in a scene, the program must not stop with a panic.
#[test]
fn no_scene_makes_the_reader_panic() {
    let words = [
        "picture",
        "camera",
        "sky",
        "material",
        "sphere",
        "plane",
        "quad",
        "triangle",
        "block",
        "cylinder",
        "cone",
        "size",
        "rays",
        "bounces",
        "seed",
        "from",
        "to",
        "up",
        "view",
        "lens",
        "focus",
        "below",
        "above",
        "color",
        "roughness",
        "index",
        "center",
        "radius",
        "point",
        "out",
        "corner",
        "right",
        "a",
        "b",
        "c",
        "turn",
        "bottom",
        "top",
        "top_radius",
        "matt",
        "metal",
        "glass",
        "light",
        "checks",
        "marble",
        "it",
        "tiny.png",
        "#102030",
        "\"",
        "//",
        "é",
        "0",
        "1",
        "1",
        "2",
        "-1",
        "1e9",
        "1e-9",
        "-1e9",
        "0.5",
        "180",
    ];
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let every = fs::read_to_string("scenes/shapes.txt").unwrap();
    let every: Vec<&str> = every.split_inclusive('\n').collect();
    let mut rng = Rng::new(31);
    let mut pick = |count: usize| rng.next_u64() as usize % count;
    let mut accepted = 0;
    for _ in 0..20_000 {
        let mut text = String::new();
        let start = pick(every.len());
        for line in &every[start..(start + 20).min(every.len())] {
            let mut line = line.to_string();
            if pick(12) == 0 {
                // Another word in place of one of them.
                let mut parts: Vec<&str> = line.split_inclusive(' ').collect();
                let word = format!("{} ", words[pick(words.len())]);
                let place = pick(parts.len());
                parts[place] = &word;
                line = parts.concat() + "\n";
            }
            text += &line;
        }
        text += "\nmaterial it glass\n";
        if let Ok(scene) = Scene::read(&text, &folder) {
            accepted += 1;
            let world = scene.world();
            let aspect = scene.settings.width as f64 / scene.settings.height as f64;
            let camera = ray_tracer::camera::Camera::new(&scene.view, aspect);
            let mut rng = Rng::new(1);
            for _ in 0..3 {
                let ray = camera.ray(rng.unit(), rng.unit(), &mut rng);
                ray_tracer::render::trace(&world, ray, 5, &mut rng);
            }
        }
    }
    assert!(accepted > 500, "{accepted}");
}

#[test]
fn the_scenes_that_come_with_the_program_can_be_read() {
    let mut names = Vec::new();
    for entry in fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/scenes")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|ending| ending == "txt") {
            let scene = Scene::open(&path).unwrap();
            assert!(!scene.objects.is_empty());
            names.push(path.file_stem().unwrap().to_str().unwrap().to_string());
        }
    }
    names.sort();
    assert_eq!(names, ["room", "shapes"]);
}

/// Some editors on Windows put an invisible mark at the start of a file and
/// end lines in two characters.
#[test]
fn files_from_windows_can_be_read() {
    let text = "\u{feff}picture\r\n    rays 7\r\n\r\ncamera\r\n    view 20\r\n";
    let scene = Scene::read(text, Path::new("")).unwrap();
    assert_eq!(scene.settings.samples, 7);
    assert_eq!(scene.view.vertical_fov, 20.0);
}

#[test]
fn the_example_in_the_guide_can_be_read() {
    // Git can give files other line endings on Windows.
    let guide = include_str!("../README.md").replace("\r\n", "\n");
    let example = guide.split("```").find(|part| part.contains("\ncamera\n"));
    let scene = Scene::read(example.unwrap(), Path::new("")).unwrap();
    assert_eq!(scene.objects.len(), 3);
}

/// The least and the most that is allowed.
#[test]
fn numbers_at_the_limits_can_be_used() {
    for text in [
        "picture\n size 1 1",
        "picture\n size 100000000 1",
        "picture\n size 1 100000000",
        "camera\n from 1 2 3\n to -1 -2 -3",
        "camera\n focus 1000000000",
        "camera\n focus 0.000000001",
        // The corners are in line with the origin, but not with each other.
        "material it glass\ntriangle\n a 1 0 0\n b 0 0 1\n c 1 0 1\n material it",
        "material it glass\ntriangle\n a 1 0 0\n b -1 1 0\n c 1 -1 0\n material it",
        "material it glass\ncone\n bottom 0 0 0\n top 0 1 0\n radius 1\n top_radius 1\n material it",
        "material it glass\ncone\n bottom 0 0 0\n top 0 1 0\n radius 0\n top_radius 1\n material it",
    ] {
        if let Err(error) = read(text) {
            panic!("{error} in\n{text}");
        }
    }
}

/// The guide names these values.
#[test]
fn what_is_left_out_has_its_usual_value() {
    let written = read(
        "picture\n size 960 540\n rays 100\n bounces 50\n seed 1\n\
         camera\n from 0 0 0\n to 0 0 -1\n up 0 1 0\n view 40\n lens 0\n focus 1\n\
         sky\n below 1 1 1\n above 0.5 0.7 1\n\
         material it glass\n index 1.5\n\
         plane\n point 0 0 0\n out 0 1 0\n material it\n\
         sphere\n center 0 0 0\n radius 1\n material it",
    );
    let short = "plane\n material it\nsphere\n radius 1\n material it\nmaterial it glass";
    for kinds in ["", "picture\ncamera\nsky\n"] {
        let left_out = read(&format!("{kinds}{short}"));
        assert_eq!(format!("{left_out:?}"), format!("{written:?}"));
    }
    assert!(written.is_ok());
}
