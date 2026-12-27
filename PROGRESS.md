# Progress

| Batch | Contents | State |
| --- | --- | --- |
| 1 | Vectors, rays, camera, spheres, smooth edges, PNG and PPM | done |
| 2 | Materials: matt, metal, glass, with reflection and refraction | not started |
| 3 | More shapes, a camera to place, blur by distance | not started |
| 4 | Speed: a tree of boxes around the shapes, several threads | not started |
| 5 | Lights, textures, scene files, final review | not started |

## State after batch 1

- Version 0.1.0. 73 tests pass, and Rust's own checker (Clippy) has no remarks.
- The sample scene was drawn a second time by a separate Python program with the textbook formulas (`tools/compare/picture.py`). Away from edges, 97.6% of the pixels, the two differ by at most 3 of 255 steps. At edges they differ by 1.1 steps on average and 35 at most, because each uses other rays within the pixel. Neither picture is brighter than the other.
- Pillow opens the PNG and the PPM and finds the same pixels in both.
- 283 deliberate mistakes were put into the code. 18 did not compile and the tests noticed 250. Of the other 15, five showed gaps in the tests, which are closed now; ten change nothing that anyone could notice.
- Speed: 3.8 seconds for 960 by 540 pixels with 100 rays each, on one thread of the build computer.

## Not done or not known

- Built and run on Linux only, not yet on Windows.
- The camera cannot be moved, and size, rays per pixel and scene are fixed in the code.
- Surfaces reflect nothing and cast no shadows, because there are no materials yet.
- PNG files are not compressed: the sample takes 1.5 MB.
- A name in a folder that does not exist is reported only after the picture has been worked out.
