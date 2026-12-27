# Progress

| Batch | Contents | State |
| --- | --- | --- |
| 1 | Vectors, rays, camera, spheres, smooth edges, PNG and PPM | done |
| 2 | Materials: matt, metal, glass, with reflection and refraction | done |
| 3 | More shapes, a camera to place, blur by distance | not started |
| 4 | Speed: a tree of boxes around the shapes, several threads | not started |
| 5 | Lights, textures, scene files, final review | not started |

## State after batch 2

- Version 0.2.0. 99 tests pass, and Clippy has no remarks.
- Known results come out right: in even light a matt ball shows exactly its own colour and a glass ball cannot be seen; glass bends light by Snell's law and mirrors it as Fresnel's equations say, at Brewster's angle and beyond total reflection too.
- The sample scene was drawn a second time by a separate Python program that works out scattering and glass in other ways (`tools/compare/picture.py`), in 96 by 54 squares with 2000 rays each. The average light differs by 0.00001 of 1, less than the 0.00003 that chance explains. Where chance plays a part the differences are 1.03 times what it explains, elsewhere at most 0.007 of 1.
- 249 deliberate mistakes were put into the code that changed. 9 did not compile and the tests noticed 230. Of the other 10, one showed a gap in the tests, which is closed now; nine change nothing that anyone could notice.
- Speed: 77 seconds for 960 by 540 pixels with 500 rays each, about 15 with the usual 100, on one thread of the build computer.

What is simplified, on purpose:

- Glass is perfectly clear and bends all colours the same way, so there are no rainbows.
- Rough metal is a simple blur around the mirrored direction, not a measured metal.
- A ray that has bounced 50 times counts as dark.

## State after batch 1

- Version 0.1.0. 73 tests pass, and Rust's own checker (Clippy) has no remarks.
- The sample scene was drawn a second time by a separate Python program with the textbook formulas (`tools/compare/picture.py`). Away from edges, 97.6% of the pixels, the two differ by at most 3 of 255 steps. At edges they differ by 1.1 steps on average and 35 at most, because each uses other rays within the pixel. Neither picture is brighter than the other.
- Pillow opens the PNG and the PPM and finds the same pixels in both.
- 283 deliberate mistakes were put into the code. 18 did not compile and the tests noticed 250. Of the other 15, five showed gaps in the tests, which are closed now; ten change nothing that anyone could notice.
- Speed: 3.8 seconds for 960 by 540 pixels with 100 rays each, on one thread of the build computer.

## Not done or not known

- Built and run on Linux only, not yet on Windows.
- The camera cannot be moved, and the size and the scene are fixed in the code.
- The only light is the sky. Lamps come in batch 5.
- Pictures with few rays per pixel are grainy, most of all behind glass.
- PNG files are not compressed: the sample takes 1.5 MB.
- A name in a folder that does not exist is reported only after the picture has been worked out.
