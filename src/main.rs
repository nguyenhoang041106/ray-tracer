use ray_tracer::camera::Camera;
use ray_tracer::output::Format;
use ray_tracer::render::{Settings, render};
use ray_tracer::sample;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Instant;
use std::{env, fs};

const SETTINGS: Settings = Settings {
    width: 960,
    height: 540,
    samples: 100,
    seed: 1,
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
    let [path] = arguments else {
        return Err("Usage: ray-tracer <picture.png or picture.ppm>".to_string());
    };
    let format = Format::from_path(path)?;

    let start = Instant::now();
    let camera = Camera::new(40.0, SETTINGS.width as f64 / SETTINGS.height as f64);
    let image = render(&sample::world(), &camera, &SETTINGS);
    let seconds = start.elapsed().as_secs_f64();

    fs::write(path, format.encode(&image))
        .map_err(|error| format!("could not write {}: {error}", path.display()))?;
    Ok(format!(
        "{}: {} by {} pixels, {} samples each, {seconds:.1} seconds",
        path.display(),
        image.width(),
        image.height(),
        SETTINGS.samples,
    ))
}
