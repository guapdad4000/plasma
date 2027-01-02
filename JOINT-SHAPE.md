# Plasma joint shape

![An identical 50/50 ring at four angles with linear and shape skinning](docs/media/joint-shape.png)

The yellow diameter follows a synthetic hinge through 130 degrees. In the bend plane, a linear blend retains 42% of this radius. The rigid blend retains 100%. These numbers describe the marked ring. Real clothing, nonuniform weights and joint locations still need inspection.

## Judge the outside of the bend first

Keep the outside of the knee, elbow, shoulder or knuckle continuous. A tight bend may overlap inside the crease. Do not move faces away from each other, shrink a limb or add a general self-intersection pass to a bind. A proximity test cannot tell a normal fold from a broken silhouette.

Inspect an unlit mesh, the wireframe and a lit close-up from the side and front. Test the bare skin and each layer of clothing separately. If a visible crossing remains, identify the bad joint, weights, edge loops or specific garment first. Keep measured contacts such as planted soles, grips, key presses and authored cloth collisions independent. Hidden overlap inside a fold is acceptable. Visible poke-through, a gap in a seam or a sliding foot still needs repair.

## Weight a new mesh

1. Record the asset digest, units, axes, bone names, parents, rest transforms and inverse binds. Check the neutral pose and mirrored sides. A replacement with different topology gets a newly measured profile.
2. Mark the hinge and crease on the mesh. Check for enough complete loops on both sides, a continuous outside contour and a clean closing seam. Check bind axes before painting. Add a support loop if the outside has too few vertices to curve.
3. Inspect the influences as a heat map. A hinge has a gradual transfer between adjacent bones. Keep strong attachment farther away. Remove stray influence from the opposite arm, leg, digit or garment. Keep legitimate webbing, shoulder and pelvic transitions. Normalize the active influences after pruning, keep UV twins consistent and check for missing, negative or non-finite weights.
4. Give twist room along the forearm. Keep the palm and its socket fixed. A rigid rotation blend can keep a section round where linear weights flatten it. Keep authored scale or shear on the affine path. Measure the available arc before adding a helper or a local pose correction.
5. Keep rings rigid across an oval. Rotate them gradually over the hinge, with a shorter rounding distance for their centres. A centre path that cuts across the elbow can move a full-width sleeve inside the arm. Preserve the width **and** the outside reach.
6. Check shoulders, wrists, finger bases, middle and tip joints, ankles, toe bases and capable toe joints individually. Test fist, open hand, supported prop, release, heel strike, toe roll and return to rest. Keep a rigid shoe rigid where the bind says so.

## Before approving a rig

- Compare the same mesh at rest, 45°, 90°, 130° and back to rest on both sides where the joint supports that range. Sweep in small increments between poses. Test a shallow bend under strong axial twist, a high bend under twist and a raised shoulder. Use the anatomical range for digits.
- Measure sectional area relative to the same rest section, outside reach from the posed hinge, minimum width, seam separation and movement between consecutive samples. For an ordered ring, exclude its duplicated seam vertex, subtract its centroid, sum the cross products of neighboring points and halve the magnitude. A nearly constant area alone cannot rule out a displaced ring.
- Compare raw poses at full speed and frame by frame. Test slow motion, a reversal, fast acting and a cut or seek. Check cloth, attachments, silhouette and shadow with effects disabled first. Recheck the finished lighting and the actual skinned hand or sole at contact.
- Preserve the original pins, motion and finished cuts. Calibrate the limits to the model. The named bind checks below are examples for this cast. They do not authorize copying vertex numbers or millimetre limits onto another actor.

## Check a Studio rig

Run from the engine root. `check` bends a synthetic 50/50 weighted section in both directions. `proof` draws the same weighted surface through both native skinning paths. The yellow line marks its diameter in the bend plane. Percentages measure radius relative to rest. Use `audit` on the actual scene. Use a new output path in an existing directory.

```sh
P=./Engine/bin/plasma
OUT=$(mktemp -d)
"$P" joints check
"$P" joints proof "$OUT/sections.png"
"$P" joints audit Examples/Mannequin.p4
"$P" joints support Examples/Mannequin.p4 "$OUT/bend.p4"
"$P" joints audit "$OUT/bend.p4"
```

`joints audit` reports every actor, including static meshes. `single` counts vertices attached to one bone. `chain` counts vertices influenced by two to four adjacent bones along a single chain. `other` identifies branches and gaps to inspect. A legitimate shoulder, pelvic blend or hand web can fall into this group. `invalid` includes bad sums, negative or non-finite weights, gaps in the packed weights, duplicate active IDs and missing bones. Invalid data fails the check. Neither the audit nor the upgrade repaints any vertex. Inspect the actual silhouette, heat map, contacts and return to rest before approval.

New `fit`, rigged `new` and `cast` scenes enable shape support. The editor also enables it for new scenes, added rigged actors and explicit rebinds. Existing `.p4` revisions 1–5 keep their original behavior. `joints support` writes a separate revision 6 copy with `skin shape` per rigged item. Preserve the source for older players. The scene still references its mesh files. Keep those assets with it. On a scene with mixed actors, remove that line for an individual actor to keep its original blend.

During native posing, a contiguous chain of rigid transforms uses a sign-aligned dual quaternion blend for positions and normals. Single weights, gaps, branches, scale, reflections and shear use the original packed transform path. External GLB players choose their own skinning algorithm. Recheck an exported pose there. This switch does not modify a measured hero bind, fit clothing or rebuild topology.

## Blood integration

The engine routines are in `Engine/src`. Use `joint_path37` and `joint_section37` to place cross sections along a bent garment. Both input directions run from distal to proximal. Positive distance moves toward the upper segment. Supply a unit hinge hint perpendicular to the shaft for a half turn. Use `joint_rigid37` before a rotation-only blend.

For a strip, use `joint_rows37` on a fresh posed grid in actor space. Each row ends in a duplicate UV seam. Supply the measured middle row and the reach in whole rows, with at least three rows on each side. Pass a scratch array of one `JointRow37` per row. A false result leaves the geometry alone. Only consume scratch on success. Apply `joint_point37` to every vertex of each affected row, including the seam. The outer rows stay fixed. Recompute geometric normals before lighting. `joint_grid37` supports the half-row hinge of a stride-two mesh.

Keep the correction in one place between posing and world projection, before normals and downstream cloth. Never feed an already corrected frame back through the strip solve. Keep the raw bind and controls available so each frame can be reproduced or sought independently.

## Guapagachi

The measured stage uses 101 character patches. The sleeves use row 19 and the trouser legs use row 16. Only patches 69, 71, 87 and 94 get this support. The original stage, live viewer, companion and snapshots use their corresponding adapters. The GG11 track has 328 rigid slots per frame. Use a separate output for a newly authored raw performance.

```bash
Engine/bin/plasma joints guapagachi PATH/Flight.pflight RAW.bin NEW.bin
```

At load time call `courier_frames37` on the whole track. Restore bind frame 110 before each use. For one frame, pass the 328 × 48 byte payload beginning at byte `16 + tick * 328 * 48` to `courier_play37`, with the character patch number, column count, pivot and point slice. Use `courier_origin37()` in stage coordinates or a zero pivot in actor-local coordinates. Keep the authored root route and lighting in the shot. This path already contains bend support. Do not also call the stage correction on a fitted GG11 frame.
