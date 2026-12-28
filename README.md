# Ray tracer

A ray tracer in Rust. It reads a scene from a text file and draws it by following light, with nothing but the standard library.

![A closed room with two lamps](docs/room.png)

## Run it

Needs [Rust](https://rustup.rs) 1.85 or newer, nothing else. On Windows, Rust itself needs Microsoft's C++ build tools, and its installer offers to get them.

```
cargo run --release -- scenes/room.txt picture.png
```

The ending of the second name decides the format: `.png` or `.ppm`. A file with that name is replaced.

A number after it says how many rays to send through each pixel, instead of the number in the scene. Few are quick and grainy, many are slow and smooth: four times the rays give half the grain.

```
cargo run --release -- scenes/room.txt preview.png 10
```

Two scenes come with it. The room above has 1000 rays for each pixel. The other one, `scenes/shapes.txt`, shows every shape under the open sky, here with 500:

![Every shape under the open sky](docs/shapes.png)

## Write a scene

A scene is a plain text file. A line that is not indented begins something, and the indented lines below it say more about it:

```
// A red ball on a white floor, with a lamp above.
camera
    from 0 1.5 5
    to 0 0.5 0
    view 40

sky
    below 0.1 0.1 0.1
    above 0.1 0.1 0.15

material white matt
    color 0.8 0.8 0.8
plane
    material white

material red matt
    color #c03020
sphere
    center 0 0.5 0
    radius 0.5
    material red

material lamp light
    color 10 9 8
quad
    corner -0.5 3 -0.5
    right 1 0 0
    up 0 0 1
    material lamp
```

A place or a direction is three numbers: how far to the right, how far up, and how far towards you (`x y z`). What follows `//` is a comment. The order does not matter. If something is wrong, the program names the line.

### The picture, the camera and the sky

Each can be there once or not at all, and so can each line in them.

| | Line | Meaning | Without it |
| --- | --- | --- | --- |
| `picture` | `size 960 540` | Width and height in pixels | 960 540 |
| | `rays 100` | Rays for each pixel | 100 |
| | `bounces 50` | How often a ray may bounce before it counts as dark | 50 |
| | `seed 1` | Another whole number gives other grain | 1 |
| `camera` | `from 0 1 5` | Where it stands | 0 0 0 |
| | `to 0 0 0` | What it looks at | 0 0 -1 |
| | `up 0 1 0` | Which way is up for it; tilts the picture | 0 1 0 |
| | `view 60` | Angle of view from the bottom of the picture to the top, in degrees | 40 |
| | `lens 0.05` | Radius of the lens; a larger one blurs more | 0, all is sharp |
| | `focus 5` | The distance at which things are sharp | that of `to` |
| `sky` | `below 1 1 1` | Its light at the lower end | 1 1 1 |
| | `above 0.5 0.7 1` | Its light at the upper end | 0.5 0.7 1 |

### Materials

`material`, a name of your choice, and one of four kinds. Each thing then has a line `material` with that name.

| Kind | Lines | |
| --- | --- | --- |
| `matt` | `color` | Scatters light in all directions |
| `metal` | `color`, `roughness` | Mirrors light. Roughness goes from 0, a clear mirror and the usual, to 1 |
| `glass` | `index` | Bends light. 1.5 is the usual, water has 1.33, diamond 2.4 |
| `light` | `color` | A lamp. Its parts can be larger than 1 |

A colour is either three amounts of light from 0 to 1, for red, green and blue, or `#rrggbb` as in web pages. Matt and metal things can have more than one colour:

| Colour | Meaning |
| --- | --- |
| `color checks #ffffff #203040 0.5` | A chess board with fields of size 0.5 |
| `color marble #f2efe8 #3b4048 0.5` | Stone with veins, about 0.5 from each other |
| `color picture photo.png` | A picture, once on each shape or side. PNG or PPM; the name starts from the folder of the scene, and needs quotes if there is a space in it |
| `color picture bricks.png 4 2` | The same picture 4 times across and 2 times up |

### Things

| | Lines | |
| --- | --- | --- |
| `sphere` | `center`, `radius` | Without a centre it is at 0 0 0 |
| `plane` | `point`, `out` | Endless. `point` is any place on it, `out` points away from it. Without them it is the floor at height 0 |
| `quad` | `corner`, `right`, `up` | A rectangle, or a slanted one: a corner, and the two sides that start there |
| `triangle` | `a`, `b`, `c` | The corners |
| `block` | `center`, `size`, `turn` | `turn 0 1 0 30` turns it 30 degrees around the direction 0 1 0. There can be several, one after the other |
| `cylinder` | `bottom`, `top`, `radius` | The middles of both ends |
| `cone` | `bottom`, `top`, `radius`, `top_radius` | Without `top_radius` it has a tip |

Numbers can go up to 1000000000, and those that are not 0 down to 0.000000001.

Some advice:

- Large lamps give soft shadows and little grain, small ones hard shadows.
- Light that reaches a matt surface by way of glass or a mirror is found only by chance. It is the grainiest part of a picture, most of all with small lamps.
- A closed room takes longer than an open scene, since light bounces more often before it gets out.
- Things that touch or cut through each other are fine. Two flat things in exactly the same place are not, since neither is in front: put a rug a millimetre above the floor.
- Give glass a closed shape, such as a sphere or a block. A flat piece of glass has no inside.

## What it does

- Light bounces from thing to thing, and with it come shadows, reflections and colour that rubs off.
- Lamps can have any shape, and rays go straight to them, so small ones give little grain too.
- Matt surfaces scatter light by Lambert's law, glass bends and mirrors it by the laws of Snell and Fresnel, metal goes from a clear mirror to brushed.
- The camera has a lens, sharp at a chosen distance.
- Every pixel is the average of many rays through random places in it, so edges are smooth.
- All cores of the processor share the work, and 10,000 things take little longer than a handful.
- The same scene gives the same picture on the same computer, down to the last bit, with any number of threads.
- Colours are worked out as amounts of light and saved as sRGB, as screens expect.

## Tests

```
cargo test
```

`tools/compare/picture.py` draws a scene a second time by a separate, simpler program and checks that the two differ by no more than chance explains. The steps are at the top of the file, the results in PROGRESS.md.

## How it is put together

| File | What is in it |
| --- | --- |
| `src/main.rs` | The command |
| `src/scene.rs` | Reads scene files |
| `src/render.rs` | Follows a ray from surface to surface, and the average for each pixel |
| `src/material.rs` | What matt, metal, glass and lamps do with a ray |
| `src/texture.rs`, `src/noise.rs` | Checks, marble and pictures on things |
| `src/lamps.rs` | Picks a lamp to send a ray to |
| `src/shapes/` | The shapes, a file for each kind: where a ray meets them, random places on them, and how they carry a picture |
| `src/shapes/span.rs` | The part of a ray inside a solid, shared by blocks and cones |
| `src/object.rs` | A shape made of a material |
| `src/world.rs` | All things and the sky |
| `src/tree.rs`, `src/bounds.rs` | Find what a ray meets first without trying everything |
| `src/camera.rs` | Where the camera stands, its lens, and the ray through each place in the picture |
| `src/vec3.rs`, `src/ray.rs`, `src/rng.rs` | Points, directions and colours; a ray; random numbers that can be repeated |
| `src/image.rs`, `src/output.rs` | The finished picture, made row by row by several threads, and its file |
| `src/picture.rs` | Pictures that are read |
| `src/png.rs`, `src/inflate.rs`, `src/ppm.rs` | The two kinds of files |
| `src/srgb.rs` | Between amounts of light and the numbers in files |

Each pixel starts its own random numbers from the seed and its place, so pixels can be made in any order and by any thread. Every thread takes the next row whenever it is done with one.

The tree divides the things in two groups with a box around each, those in two again, and so on, cutting where a ray has the least to try on average (the surface area heuristic). A ray skips every box that it misses or that begins behind what it has already hit.

Where a ray meets a matt surface, one ray goes to a random place on a lamp and another one on in a random direction. Either can find the same lamp, so each counts for the more, the better it is at finding it (multiple importance sampling). A ray that has little light left to bring back may end early, and the others then count more, so the picture gets no darker (Russian roulette).

## Licence

MIT, see LICENSE.
