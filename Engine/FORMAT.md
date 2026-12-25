# PBP1 · frozen Pinstripe scene

The source is a posed triangle mesh with an orthographic camera and analytic floor contact patches. The format contains no BVH, ray hits, shaded image, texture atlas or sample cache. Plasma exports these scenes in src/camera.blood. See src/shot.blood for validation and src/pin.blood for the shader.

All scalars are little-endian. u32 is unsigned 32-bit and f32 is IEEE 754 single precision. A V consists of x, y and z as three consecutive f32 values. Records are tightly packed.

| Byte offset | Field | Type |
| ---: | --- | --- |
| 0 | Magic PBP1 | 4 ASCII bytes |
| 4 | Vertex count n | u32 |
| 8 | Face count f | u32 |
| 12 | Contact patch count p | u32 |
| 16 | Span | f32 |
| 20 | Tilt in degrees, retained for reference. The camera basis already accounts for tilt. | f32 |
| 24 | Aim point | V |
| 36 | Eye direction | V |
| 48 | Right direction | V |
| 60 | Up direction | V |

After the 72-byte header, read these arrays in order.

| Count | Bytes per item | Fields |
| ---: | ---: | --- |
| p | 24 | V center, f32 sx, f32 sy, f32 weight |
| n | 48 | V position, V normal, V local color, V attributes (surface coordinates and material ID) |
| f | 16 | u32 a, b, c, kind |

Faces use zero-based vertex indices. Kind values 0 through 4 select gel, crystal, air, solid and accent. Pinstripe's separate vertex material IDs are defined in src/form.blood. The decoder requires an exact file length of 72 + 24p + 48n + 16f bytes. It supports up to 512 patches, six million vertices and twelve million triangles.

The mesh routines, studio shading, optics, image integrator and OBJ writer also work with geometry constructed inside Blood. See src/demo.blood for procedural examples independent of this format.
