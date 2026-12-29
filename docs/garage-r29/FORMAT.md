# P29A · portable room exchange

A set is one zlib stream. All offsets below refer to the inflated little-endian payload. The reader caps compressed input at 24,000,000 bytes and expansion at 22,000,000. The schema has fixed image and lens counts. Reject other versions and any extra inflated bytes.

| Offset | Data |
| --- | --- |
| 0 | Four ASCII bytes `P29A` |
| 4 | Triangle count N, u32, 1 to 160,000 |
| 8 | Pose count 360, u32 |
| 12 | Reserved u32, zero |
| 16 | 360 camera records, 64 bytes each |
| 23,056 | N triangle records, 32 bytes each |
| 23,056 + 32N | Three sequential 2048² byte planes for the room |
| After the room | Four sequential 1024² byte planes for the near deck |

## Camera

A record contains 16 finite IEEE 754 floats. The first four triplets are eye position in metres, right, up and forward. Y points up. The basis satisfies `cross(right, up) = -forward`. The final scalars are the tangent of half the vertical field of view, the horizontal and vertical shutter offsets in UV units, then exposure gain. Frame zero corresponds to the start of the garage segment. There are 60 poses per second.

## Triangle

Byte zero is a mask. Bit 0 selects charted material, bit 1 marks the horizontal floor. Byte one holds a nonzero material index. Three consecutive ten-byte vertices follow. Winding faces outward. A vertex starts with three unsigned 16-bit coordinates. Divide by (1600, 4096, 800), then subtract (20, 8, 64) to recover metres. The remaining four bytes carry either two unsigned normalized 16-bit chart coordinates or three bytes of vertex radiance followed by a reserved byte. Decode a radiance channel as `32 * (channel / 255)^3`.

## Material planes

Samples run along positive U, then positive V. Keep two texels of padding around islands. Let G be the first plane byte. In the second plane the upper and lower nibbles are red and blue offsets. Subtract 8 from each, multiply by 2 and add to G. Clamp negative values to zero. Divide each channel by 255 and cube it to recover linear energy. Decode before filtering.

The third plane carries roughness in the upper nibble and water coverage in the lower. Scale them to 0–0.8 and 0–1. The deck has an extra XZ slope pair. Subtract 8 from each nibble and divide by 170. The denser chart spans X from −6 to +6 metres and Z from −14 to +2 metres. Fade its outer 3.5% into the larger chart.

This portable preset fixes the camera clock, Y-up floor and P2 fixture locations. Different sets can reuse the rasterizer and optics with their own fixture data. The exchange carries no skeleton, joint track, audio or framebuffer.
