# Service Hours · Garage R29

A quiet six-second walk on P2. The camera drifts toward the stairwell while a figure stands in shadow at the right. A pipe, a joint and the bottom edge of a door give water somewhere to go.

**Studio reference** · 1920 × 1080 · 60 Hz · 360 frames · 48 kHz stereo

![Original and R29 at the same point in the six-second walk](before-after.jpg)

[Original](before.jpg) · [First lighting pass](light.jpg) · [Bay and fixture revision](bays.jpg) · [Concrete revision](concrete.jpg) · [Approved R29](benchmark.jpg) · [Interactive comparison](index.html)

The comparison uses director tick **562**. The garage starts at tick 384, so this is local frame **178**, about 2.97 seconds in. Both endpoints come from decoded film frames. The intermediate architectural and concrete proofs are native stills resolved to the same output size. The final camera has a new lens response, so edges move slightly. Open the local HTML from a checkout to drag the divider. GitHub presents the static plates directly.

## Three useful places to look

![Matching crops of the light housings, stair enclosure and puddled slab](details.jpg)

- **Overhead.** The corridor has several generations of fixtures. Short retrofit fittings cross the original runs. Empty clips, cable trays, red service pipes and hangers break up the ceiling. Light reaches the slab from an extended source.
- **At the far end.** The shutter, stair reveal and service door occupy different depths. A warm bulb inside the stair enclosure grazes the jamb. Place mineral trails downstream of leaks, repair the damage in local patches and chip edges where trolleys turn. [See the separate Stair 02 inspection angle.](stair.jpg)
- **At your feet.** Weathered concrete, a dark damp film and standing water have different reflection widths. Low spots connect across the slab. Fine ripples move the reflected tube, while the painted lane and aggregate stay fixed in world space.

## Run the room in pure Blood

The public example is a **re-renderable 3D set**. It includes the static architecture, the compact surface bake and all 360 camera poses. The Studio film also uses the production actor, live character shadows, full-resolution material layers, a corner reflection probe and sound. Those private elements stay in Studio. The following frame is from the public CPU command.

![Public Plasma renderer at frame 178 with the empty P2 garage](public.jpg)

Use the Linux toolchain in [BUILD.md](../../BUILD.md) with Blood 0.0.20. From the repository root, choose fresh output names.

```sh
./scripts/build
./Engine/bin/plasma garage29 Examples/P2.p29 anchor.png 178 1920
./Engine/bin/plasma garage29 Examples/P2.p29 reveal.png 160 640 beauty 36
./scripts/check-garage29
```

The first command after the build writes a full-HD still. The next streams a 36-frame animated PNG at 60 Hz. The renderer seeks by tick and needs no window, GPU device, external graphics API or actor files for this path. The main executable retains its standard link dependencies.

| Argument | Meaning |
| --- | --- |
| Set and output | A compressed P29A file and a fresh path ending in `.png` |
| Frame | First frame, 0 through 359 |
| Width | A multiple of 32 from 320 through 1920. Default 1280, aspect 16∶9 |
| Pass | `beauty` by default, or a diagnostic below |
| Count | 1 for a PNG. More than 1 for APNG, ending within the take |

## Follow the reflection

![Lamp, wet slab, virtual camera and native diagnostic passes](reflection.jpg)

| Pass | What it reveals |
| --- | --- |
| [base](base.jpg) | Same lens and static material response, with the live floor reflection and direct gloss disabled |
| [water](water.jpg) | Cyan shows pool coverage. Red shows roughness. Other surfaces stay black |
| [mirror](mirror.jpg) | The reflected room, clipped above the slab, before the surface filter |
| [depth](depth.jpg) | Camera-space distance compressed for inspection, with nearby surfaces brighter |
| `pinhole` | The direct projection, with film response and grain, without optical distortion, shutter integration or glare |
| [beauty](public.jpg) | Four rotated coverage samples, moving highlights, reflected radiance and the final lens |

### What runs where

1. Studio measures static transport on **94,975 occluding triangles**. A 4096² direct-light atlas shares geometry with a 1536² indirect solve over four bounces. A separate treatment stores radiance on narrow services. The **4,350** fitted parts include pipes, racks, brackets, railings and small fittings. The public set contains **96,407 drawn triangles**, including luminous faces excluded from the occlusion solve.
2. [The rasterizer](../../Engine/src/garage29.blood) clips at the near plane, interpolates reciprocal depth and samples a compact room chart plus a denser deck crop. Positions, UVs and camera poses produce both views. There are no photographed backgrounds in the set.
3. [The fixture integrator](../../Engine/src/garage29_lights.blood) integrates along each fluorescent diffuser at three Gauss–Legendre nodes. Angular width bounds the GGX highlight. In the portable example a local lighting estimate attenuates highlights in occlusion.
4. [The water and lens functions](../../Engine/src/garage29_optics.blood) mirror geometry about the floor. Roughness selects and blends levels of the linear HDR pyramid. Radial slopes disturb the reflected ray near two drips. A soft shoulder, highlight scatter and source-tick grain come last. The operator's roll, drift, exposure and short shutter offsets come from the same recorded take.
5. [Tests](../../Engine/src/garage29_tests.blood) cover clipping, depth, mirror winding, roughness, Fresnel, ripple continuity, sensor determinism and input limits. [The integration check](../../scripts/check-garage29) decodes a sequence and a seek to the same frame, checks the APNG clock, compares the pixels and exercises failure paths.

The public surface bake consolidates static lighting and some view-dependent material response at a reference pose. It trades close-up detail and full dynamic relighting for a compact standalone example. Lighting and water routines accept ordinary linear values for reuse. [P29A layout and limits](FORMAT.md) describe the exchange file.

## Check it in motion

![Four camera positions, feature motion from all 360 frames and audio sample rate](motion.jpg)

The Studio film uses ticks 384–743 inclusive. The chart tracks image features in adjacent decoded frames. It reports screen displacement, which includes perspective and scene motion. It does not measure render speed. The presentation clock has 360 distinct decoded thumbnails, 6.000 seconds and 288,000 presented stereo samples per channel. The source frames warm cloth and motion from tick zero before seeking.

**Studio master SHA-256** · `09255389d64211aabf349b448f6cd7a4fdf76f69aeb38dfcf94960a829b17d76`

[Set checksum](set.sha256) · [Materials and credits](../../CREDITS.md#garage-r29) · [Return to Plasma](../../README.md)
