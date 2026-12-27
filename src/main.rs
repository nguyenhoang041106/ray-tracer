use ray_tracer::camera::Camera;
use ray_tracer::output::Format;
use ray_tracer::render::{Settings, render};
use ray_tracer::sample;
use std::num::NonZero;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;
use std::{env, fs, thread};

const SETTINGS: Settings = Settings {
    width: 960,
    height: 540,
    samples: 100,
    bounces: 50,
    seed: 1,
    threads: 1,
};

fn main() -> ExitCode {
    let arguments: Vec<PathBuf> = env::args_os().skip(1).map(PathBuf::from).collect();
    match run(&arguments) {
        Ok(message) => {
            println!("{message}");
            ExitCode::SUCCESS
        }
        Err(reason) => {
            eprintln!("{reason}");
            ExitCode::from(2)
        }
    }
}

fn run(arguments: &[PathBuf]) -> Result<String, String> {
    let (path, samples) = match arguments {
        [path] => (path, SETTINGS.samples),
        [path, samples] => (path, rays_per_pixel(samples)?),
        _ => {
            return Err(
                "Usage: ray-tracer <picture.png or picture.ppm> [rays per pixel]".to_string(),
            );
        }
    };
    let format = Format::from_path(path)?;
    let threads = thread::available_parallelism().map_or(1, NonZero::get);
    let settings = Settings {
        samples,
        threads,
        ..SETTINGS
    };

    let start = Instant::now();
    let camera = Camera::new(
        &sample::view(),
        SETTINGS.width as f64 / SETTINGS.height as f64,
    );
    let image = render(&sample::world(), &camera, &settings);
    let seconds = start.elapsed().as_secs_f64();

    fs::write(path, format.encode(&image))
        .map_err(|error| format!("could not write {}: {error}", path.display()))?;
    Ok(format!(
        "{}: {} by {} pixels, {samples} rays each, {seconds:.1} seconds, threads: {threads}",
        path.display(),
        image.width(),
        image.height(),
    ))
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
