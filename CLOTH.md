# Directing the silk in Flight

The two red panels flutter independently. Watch the open hems in frame 12 and the updraft around frames 177–187. The necktie has its own motion throughout the 804-frame shot.

## Try a different take

Copy [scene/Flight.pflight](scene/Flight.pflight) beside the original so it can still find the scene data. Replace the existing `cloth` line in the copy. Each take reads its settings at startup.

| Desired motion | Setting |
| --- | --- |
| Original Plasma settings | `cloth 1 1.00 1.00 1` |
| Quieter, firmer cloth | `cloth 1 0.55 1.45 1` |
| Stronger gusts, looser folds | `cloth 1 1.12 0.96 1` |
| Live panels with the tie following its authored pose | `cloth 1 1.00 1.00 0` |
| Sculpted panels on the lift track, dynamics off | `cloth 0 1.00 1.00 0` |

The four numbers control the master switch, wind multiplier (0–2), stiffness (0.25–3) and tie switch. The switches take 0 or 1. At zero wind, gravity, inertia and contact still move the panels. The `silk` line multiplies red, green and blue independently from 0 to 4. Keep `silk 1 1 1` for the original dye.

With the copy named `Breeze.pflight`, compare the same instant and check the solver.

```sh
./Engine/bin/plasma flight scene/Flight.pflight still 178 original.png 960 2
./Engine/bin/plasma flight scene/Breeze.pflight still 178 breeze.png 960 2
./Engine/bin/plasma flight scene/Breeze.pflight audit
```

## What moves

[cloth9.blood](Engine/src/cloth9.blood) advances 2,213 particles at 120 Hz. After 36 settling steps, each 24 fps movie frame advances five steps. The 51 points along the gathered edges follow the lift track. Elastic support preserves the flying silhouette. Gravity (9.81 m/s²), two-sided air pressure on 85 g/m² cloth, drag and two launch gusts drive the rest.

Extended position-based dynamics (XPBD) applies 12,602 constraints for stretch, shear and bending. [cloth9_surface.blood](Engine/src/cloth9_surface.blood) filters displacement along the length of each panel, then interpolates it over all 83,840 original vertices to keep the sculpted pleats. [flight9_pose.blood](Engine/src/flight9_pose.blood) drives eight tie sections with a moving knot and a shirt stop.

## Interpreting the audit

Panel statistics cover frames 0–215, before the silk leaves the shot. RMS and peak offsets measure deformation in metres relative to the moving support. Strain measures absolute fractional changes in structural edge lengths. A mean of 0.003 means 0.3%. Check the maximum separately for local stretching, especially in stronger gusts. Pin drift should stay at zero.

Thirteen moving spheres approximate the actors. Contact counts record corrected particles per step. Actors do not react to the fabric. The panels have no self-collision or mutual collision, so tight folds can intersect. This setup relies on Flight’s specific mesh order and staging.
