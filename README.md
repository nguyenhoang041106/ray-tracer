# Ray tracer

A ray tracer in Rust that renders scenes to image files. It is being built in five batches. **So far it draws one built-in scene: every shape and every material, seen through a lens.**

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

- spheres, boxes at any angle, cylinders, and cones with or without a tip, from outside or inside
- flat shapes: endless planes, triangles, and rectangles or slanted quads
- a camera that can stand anywhere, look anywhere and be tilted, with a chosen angle of view
- blur by distance: a lens of any size, sharp at a chosen distance
- matt surfaces, which scatter light by Lambert's law
- metal, from a clear mirror to brushed
- glass, which bends and mirrors light by the laws of Snell and Fresnel, also with air inside
- light that bounces up to 50 times, and with it shadows, reflections and colour that rubs off
- a sky that fades from white to blue
- smooth edges: every pixel is the average of many rays through random places in it
- work shared between all cores of the processor
- scenes with many things: 10,000 take little longer than a handful
- the same picture in every run on the same computer, down to the last bit, with any number of threads
- colours worked out as amounts of light and saved as sRGB, as screens expect
- PNG files (uncompressed) and PPM files

Planned: lights, textures and scene files.

## A scene of your own

Until scene files come in batch 5, a scene is written in Rust, in `src/sample.rs`:

```rust
Object::new(
    Block::new(center, size).turned(axis, degrees),
    Material::matt(color),
)
```

`view()` in the same file places the camera: where it stands, what it looks at, the angle of view, the size of the lens (0 keeps everything sharp) and the distance at which things are sharp.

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
| `src/shapes/` | The shapes, a file for each kind, and where a ray meets them |
| `src/shapes/span.rs` | The part of a ray inside a solid, shared by boxes and cones |
| `src/object.rs` | A shape made of a material |
| `src/material.rs` | What matt, metal and glass do with a ray |
| `src/bounds.rs` | Boxes around things, and whether a ray meets one |
| `src/tree.rs` | Finds what a ray meets first without trying everything |
| `src/world.rs` | All things and the sky |
| `src/camera.rs` | Where the camera stands, its lens, and the ray through each place in the picture |
| `src/rng.rs` | Random numbers that can be repeated |
| `src/render.rs` | Follows a ray from surface to surface, and the average for each pixel |
| `src/image.rs` | The finished picture, made row by row by several threads, and light turned into sRGB |
| `src/png.rs`, `src/ppm.rs`, `src/output.rs` | The files |
| `src/sample.rs` | The built-in scene and its view |
| `src/main.rs` | The command |

Each pixel starts its own random numbers from the seed and its place, so pixels can be made in any order and by any thread. Every thread takes the next row whenever it is done with one.

The tree divides the things in two groups with a box around each, those in two again, and so on, cutting where a ray has the least to try on average (the surface area heuristic). A ray skips every box that it misses or that begins behind what it has already hit.

## Licence

MIT, see LICENSE.
