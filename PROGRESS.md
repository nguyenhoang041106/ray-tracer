# Progress

| Batch | Contents | State |
| --- | --- | --- |
| 1 | Vectors, rays, camera, spheres, smooth edges, PNG and PPM | done |
| 2 | Materials: matt, metal, glass, with reflection and refraction | done |
| 3 | More shapes, a camera to place, blur by distance | done |
| 4 | Speed: a tree of boxes around the shapes, several threads | done |
| 5 | Lights, textures, scene files, final review | done |

## State after batch 5

- Version 1.0.0. 217 tests pass, and Clippy has no remarks. It builds and passes its tests with Rust 1.85, the oldest version that it promises, and with 1.100.
- New: lamps of any shape; checks, marble and pictures from PNG and PPM files; scene files, with mistakes named by their line; the command takes a scene and a picture. `scenes/room.txt` shows the new things, `scenes/shapes.txt` is the scene that was built in before.
- The room, 960 by 540 pixels, takes 53 seconds with its 200 rays for each pixel on the 4 cores of the build computer, and 4 minutes with the 1000 of the picture in the guide. It takes longer than the open scene because light bounces about in it. `scenes/shapes.txt` takes 5 to 6 seconds with its 100 rays, as before.
- Known results come out right: a lamp in the form of a ball lights the floor as the formula says, and a closed round room is as bright as the formula for its colour and lamp says. Each shape used as a lamp gives as much light by the rays that go straight to it as by rays that find it by chance.
- Both scenes were drawn a second time by the separate Python program, which now reads scene files with a reader of its own and finds lamps in another way (`tools/compare/picture.py`). For the room, with lamps dimmed so that nothing is brighter than white, 1000 rays for each of 96 by 54 squares: the average light is 0.02933 in both, and where chance plays a part the differences are 0.93 times what it explains. For the shapes, with 2000 rays: 1.02 times, and the average differs by 0.0001 of 1, which is the rounding of the file.
- The change to scene files did not change the picture: with the same numbers, the old scene came out the same bit for bit.
- PNG files of every kind but interlaced are read. 300 random ones came out exactly as Pillow, a widely used library, reads them.
- More than 40,000 random scenes were drawn, over half of them with very large and very small numbers. That showed three flaws, fixed now, which could each give a black pixel: glass where the ray leaves along the surface (the only one likely in an ordinary scene, and then rarely), a picture on the tip of a cone, and a lamp too small for its distance. Afterwards none of 11,912 such scenes had a broken pixel.
- 1306 small mistakes were planted in the files that are new or that lamps, textures and scenes use. The tests notice 1139 of them, 78 do not compile, and 89 pass: they change nothing that can be seen, such as a tie or the space set aside in advance, or concern the wording or a limit that has no exact value. Seven tests were added on the way for gaps that this showed; none of them found a mistake in the program.

What is simplified, on purpose:

- Light that reaches a matt surface by way of glass or a mirror is found only by chance, so it is grainy with small lamps.
- An endless plane can be a lamp, but is found only by chance.
- Interlaced PNG files, JPEG files and pictures over 100 million pixels are refused.
- What is brighter than white is cut off in the file.

## State after batch 4

- Version 0.4.0. 150 tests pass, and Clippy has no remarks.
- The sample scene, 960 by 540 pixels with 100 rays each, takes about 5 seconds on the 4 cores of the build computer; version 0.3.0 took 38. On one core it takes 19. With 500 rays it takes about 24 seconds; before it was 192.
- The sample has only 17 things, so nearly all of that comes from the four cores and from less work for each try. The tree pays off with many things: a field of 10,000 is drawn about 280 times as fast as by trying them one by one, and 100,000 take only a fifth longer than 10,000. Making the tree takes 0.03 seconds for 10,000 things and 0.6 for 100,000.
- The picture stays the same, bit for bit. With 500 rays, about 260 million in all, the tree gives exactly what trying everything one by one gives, and one thread gives the same as four.
- That comparison found a flaw from batch 3, fixed now. A cone could report a hit exactly at the limit that it was given, so where a cone stands on the floor, a ray now and then hit the cone although the floor came first in the list. It changed one pixel of the sample with 500 rays, by one step of 256.
- 379 deliberate mistakes were put into the code that changed. 22 did not compile and the tests noticed 295. Of the other 62, 20 showed gaps in the tests, which are closed now; 42 change only speed, tolerances or exact ties.

What is simplified, on purpose:

- Hits on flat shapes get imprecise when they are more than about a million times as far away as they are large, such as a tile of 1 mm from 1 km. That is the price for leaving no gaps between triangles that share a side.

## State after batch 3

- Version 0.3.0. 131 tests pass, and Clippy has no remarks.
- New: planes, quads, triangles, boxes at any angle, cylinders and cones; a camera that can stand and look anywhere; a lens that blurs what is out of focus.
- Every solid was tried with 20,000 random rays against a function that only knows which points are inside. No ray slips through between two triangles that share a side (100,000 tried).
- The new sample scene was drawn a second time by the separate Python program, which finds the hits in other ways. With 2000 rays for each of 96 by 54 squares, differences are 1.03 times what chance explains where chance plays a part, and at most 0.007 of 1 elsewhere. The average light in the file is 0.0001 of 1 lower, which is the rounding to 256 steps: unrounded, the averages differ by 0.00001, less than the 0.00002 that chance explains.
- That comparison found a flaw from batch 1, fixed now. Pictures with neighbouring seeds used the same random numbers in other pixels, so averaging them removed less noise than it should. A single picture was never wrong.
- 338 deliberate mistakes were put into the code that changed. 26 did not compile and the tests noticed 282. Two of the other 30 showed a gap in the tests, which is closed now; 28 change nothing that matters, such as tolerances, defaults and exact ties.
- Speed: 38 seconds for 960 by 540 pixels with 100 rays each on one thread of the build computer, 192 with 500. Slower than batch 2 because the scene has more kinds of things and every ray still tries all of them. Batch 4 is about that.

What is simplified, on purpose:

- Flat shapes have no thickness, so they cannot be glass.
- The lens is a perfect thin one with a round opening.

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

- Not tried on a real Windows computer. A Windows program, built on Linux with Rust's target `x86_64-pc-windows-gnu`, passes all 217 tests in Wine 9.0, which runs Windows programs on Linux, and draws both scenes there exactly as the Linux program does. Two tests had to be changed for that, not the program: one used a folder name that Windows does not allow, the other took for granted how lines end in the README.
- Rust 1.85 to 1.100 is known only from both ends; the versions in between were not tried.
- Pictures with few rays per pixel are grainy, most of all behind glass.
- PNG files are not compressed: 960 by 540 pixels take 1.5 MB.
