# Ray tracer

A ray tracer in Rust that renders scenes to image files. It is being built in five batches. **So far it draws one built-in scene: matt, metal and glass spheres under a sky.**

![The sample scene](docs/sample.png)

## Run it

Needs [Rust](https://rustup.rs) 1.85 or newer, nothing else:

```
cargo run --release -- picture.png
```

The file name decides the format: `.png` or `.ppm`. A file with that name is replaced.

A number after it says how many rays to send through each pixel, 100 if there is none. Few are quick and grainy, many are slow and smooth: four times the rays give half the grain. The picture above has 500.

```
cargo run --release -- preview.png 10
```

## What works now

- spheres of any size, near or far, seen from outside or inside
- a camera at a fixed place, with a chosen angle of view
- matt surfaces, which scatter light by Lambert's law
- metal, from a clear mirror to brushed
- glass, which bends and mirrors light by the laws of Snell and Fresnel, also with air inside
- light that bounces up to 50 times, and with it shadows, reflections and colour that rubs off
- a sky that fades from white to blue
- smooth edges: every pixel is the average of many rays through random places in it
- the same picture in every run, down to the last bit
- colours worked out as amounts of light and saved as sRGB, as screens expect
- PNG files (uncompressed) and PPM files

Planned: more shapes, a camera to move and blur by distance; speed; lights, textures and scene files.

## Tests

```
cargo test
```

`tools/compare/picture.py` draws the sample scene a second time by a separate, simpler program and checks that the two differ by no more than chance explains. The steps are at the top of the file, the results in PROGRESS.md.

## How it is put together

| File | What is in it |
| --- | --- |
| `src/vec3.rs` | Points, directions and colours |
| `src/ray.rs` | A ray |
| `src/sphere.rs` | Spheres, and where a ray meets them |
| `src/material.rs` | What matt, metal and glass do with a ray |
| `src/world.rs` | All spheres and the sky, and what a ray meets first |
| `src/camera.rs` | The ray through each place in the picture |
| `src/rng.rs` | Random numbers that can be repeated |
| `src/render.rs` | Follows a ray from surface to surface, and the average for each pixel |
| `src/image.rs` | The finished picture, and light turned into sRGB |
| `src/png.rs`, `src/ppm.rs`, `src/output.rs` | The files |
| `src/sample.rs` | The built-in scene |
| `src/main.rs` | The command |

Each pixel starts its own random numbers from the seed and its place, so pixels can be made in any order. That is meant for sharing the work between threads in batch 4.

## Licence

MIT, see LICENSE.
