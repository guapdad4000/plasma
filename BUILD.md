# Building the handoff

For a Git checkout, start with the [Blood toolchain](#rebuild-plasma) and run `./scripts/build` from the root. The engine binary is generated locally. Use `./scripts/check-upgrades` for the headless fixtures or `./scripts/check` for native release and guarded tests plus Garage and the integration checks. FFmpeg is required for decoded frame comparisons. Use `node mcp/test-rigs.mjs` for the MCP server.

The Flight and Prisma sections of `scripts/check` run when their handoff files exist. Use `PLASMA_FLIGHT_DIR` for the directory containing `Flight.pflight` and its dependencies. Use `PLASMA_PRISMA_DIR` for the one containing `Prisma/` and `Comparison.jsonl`. Missing optional roots report a skip. An incomplete or explicitly requested fixture fails the check. Keep those files outside Git.

## Run a built executable

Linux x86-64, glibc, the OpenGL and EGL loaders and their normal runtime dependencies are required. Run `ldd Engine/bin/plasma` to diagnose missing libraries. No display is needed for Flight, headless stills or the cloth audit. The .p4 editor uses a local X11 or XWayland display. The GPU depth feature belongs to the interactive .p4 editor. Flight renders on the CPU.

Use FFmpeg with libx264 and AAC plus ffprobe for movies. Shell helpers use Bash and GNU utilities. The comparison statistics use Python 3 with only its standard library. The additional historical verification script under Proof/Flight/Prisma also uses Pillow. The ZIP includes finished movies for viewing on systems without the Linux toolchain.

## Rebuild Plasma

The exact upstream [Blood 0.0.20 Linux x86-64 distribution](https://github.com/anomalyco/blood/releases/download/v0.0.20/blood-0.0.20-linux-x86_64.tar.gz) is in Dependencies beside the checkout. Its compiler, standard library and notices should stay together. This machine used Clang 21, LLD 21, native development headers and the EGL and GL link libraries. Provide the system tools on PATH. The distribution does not install them.

~~~bash
printf '%s  %s\n' 84c56ebaf9043debfb346ecb1e1463bfe58f95ad533884f2b26b890d7d7d91c7 Dependencies/blood-0.0.20-linux-x86_64.tar.gz | sha256sum -c -
mkdir -p build/compiler
tar -xzf Dependencies/blood-0.0.20-linux-x86_64.tar.gz -C build/compiler
export PATH="$PWD/build/compiler:$PATH"
./scripts/build
./scripts/check
~~~

The build script runs the checks and compiles the complete package in Engine/src with `blood build --release --opt 3 --lto full`. It writes Engine/bin/plasma. The check script also runs release and guarded tests, compares a random-access still to continuous playback and reruns the original 75 reference cases. The compiler may cache test results. Use a fresh extracted tree for a cold run.

## Regenerate the assets

For an ordinary render the files in scene are sufficient. The optional importer and C++ reference build require GCC with C++20 and OpenMP. The six headers from the local [Prisma renderer](https://github.com/Mdx2025/prisma-render/tree/f07344515cd99cd001a8ac2b4f629a60ac960b66) at f07344515cd99cd001a8ac2b4f629a60ac960b66 are kept separately under Dependencies/prisma-render/include in the private handoff. To use your own checkout set PRISMA to its absolute path. Its hashes and the original Flight source hashes are in [the reference proof](Proof/Flight/Prisma).

~~~bash
./scripts/reimport build/import
./Engine/bin/plasma flight build/import/scene/Flight.pflight still 12 build/rebuilt.png
./scripts/benchmark build/import/Source/flight build/pairs
~~~

The destination must be new. Allow several GB of scratch space. The script copies the original source, builds and runs its volume generators and calls the original Flight executable once to produce the two irradiance caches. That one picture is discarded. The adapter evaluates the original poses and writes only geometry, light, material and key data. The Blood cloud packer writes sky.vol. The final audit uses the imported take. Native fast-math settings and CPU differences can change the last bits of the C++ bakes.

For the original reference movie use the scratch copy. This invokes the unmodified C++ pipeline. The original helper writes files into its own working directory.

~~~bash
export PRISMA="$PWD/Dependencies/prisma-render"
(cd build/import/Source && bash rebuild.sh check)
(cd build/import/Source/flight && WIDTH=1920 SS=3 bash render.sh ../renders)
./scripts/render build/Flight.mp4
./scripts/review build/Compare.mp4 build/import/Source/renders/Flight.mp4 build/Flight.mp4
~~~

The review page expects Prisma.mp4, Plasma.mp4 and Compare.mp4 beside index.html. Keep the supplied reference files if you want to reproduce the measurements with `python3 scripts/measure.py`. That script writes a fresh report under build/metrics. The older [Prisma verification script](Proof/Flight/Prisma/measure.sh) also compares the original user-supplied Flight.mp4 and requires that original archive extracted separately.

## Provenance and scope

The Blood compiler is an upstream dependency. See [notices](Engine/notices) for its MIT license, third-party and Unicode notices and the DejaVu terms. The original Flight source and sound came from the supplied archive. Its source tree is preserved under reference/Prisma/Source. The private Prisma header snapshot had no top-level license file in the local checkout. No rights for third-party code or the film are being reassigned. The scripts never fetch dependencies, install system packages or publish the project.
