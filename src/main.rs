use ray_tracer::camera::Camera;
use ray_tracer::output::Format;
use ray_tracer::render::render;
use ray_tracer::scene::Scene;
use std::num::NonZero;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;
use std::{env, fs, thread};

const USAGE: &str = "Usage: ray-tracer <scene.txt> <picture.png or picture.ppm> [rays per pixel]";

fn main() -> ExitCode {
    let arguments: Vec<PathBuf> = env::args_os().skip(1).map(PathBuf::from).collect();
    match run(&arguments) {
        Ok(()) => ExitCode::SUCCESS,
        Err(reason) => {
            eprintln!("{reason}");
            ExitCode::from(2)
        }
    }
}

fn run(arguments: &[PathBuf]) -> Result<(), String> {
    let (scene_path, path, rays) = match arguments {
        [scene, path] => (scene, path, None),
        [scene, path, rays] => (scene, path, Some(rays_per_pixel(rays)?)),
        _ => return Err(USAGE.to_string()),
    };
    // Whatever can go wrong should do so before the work, not after it.
    let format = Format::from_path(path)?;
    check_place(path)?;
    let scene = Scene::open(scene_path)?;
    let mut settings = scene.settings;
    settings.samples = rays.unwrap_or(settings.samples);
    settings.threads = thread::available_parallelism().map_or(1, NonZero::get);

    println!(
        "{}: {} by {} pixels, {} rays for each, threads: {}",
        scene_path.display(),
        settings.width,
        settings.height,
        settings.samples,
        settings.threads,
    );
    let start = Instant::now();
    let aspect_ratio = settings.width as f64 / settings.height as f64;
    let camera = Camera::new(&scene.view, aspect_ratio);
    let image = render(&scene.world(), &camera, &settings);
    fs::write(path, format.encode(&image))
        .map_err(|error| format!("could not write {}: {error}", path.display()))?;
    let seconds = start.elapsed().as_secs_f64();
    println!("{}: done in {seconds:.1} seconds", path.display());
    Ok(())
}

/// Checks that a picture can be written to the path.
fn check_place(path: &Path) -> Result<(), String> {
    if path.is_dir() {
        return Err(format!("{} is a folder", path.display()));
    }
    match path.parent() {
        Some(folder) if !folder.as_os_str().is_empty() && !folder.is_dir() => {
            Err(format!("there is no folder {}", folder.display()))
        }
        _ => Ok(()),
    }
}

fn rays_per_pixel(argument: &Path) -> Result<u32, String> {
    argument
        .to_str()
        .and_then(|text| text.parse().ok())
        .filter(|&number| number > 0)
        .ok_or_else(|| {
            format!(
                "the rays per pixel must be a whole number above zero, not \"{}\"",
                argument.display()
            )
        })
}
