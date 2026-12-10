# Source patches

The recipe changes upstream's source in five places. Each change is a unified
diff in this directory, applied by the recipe with `git apply` to the checkout
it fixes (`src/patches.rs`): the GStreamer monorepo
(`target/gstreamer/src-<target>/`), after the meson subprojects it touches are
unpacked, or SVT-AV1 (`target/gstreamer/src-svtav1/`). The paths in a patch are
relative to the root of that checkout.

A patch that does not apply is an error, not a warning: the source it patches
has moved on, and a GStreamer bump must not drop a fix without anyone noticing.
Applying a patch twice is harmless; the recipe recognises a tree the patch has
been applied to.

The header of every patch (the lines before the first `diff`, which `git apply`
ignores) says what is wrong without it and why the change fixes it.

| Patch | Changes | Targets | License of the changed file |
|---|---|---|---|
| `gst-plugins-bad-svtav1enc-low-delay.patch` | `ext/svtav1/gstsvtav1enc.c` of gst-plugins-bad 1.28.9: the packet loop no longer blocks in SVT-AV1's low-delay mode | all | LGPL-2.1-or-later |
| `gst-plugins-bad-nvcodec-av1-temporal-layers.patch` | `sys/nvcodec/` of gst-plugins-bad 1.28.9: NVENC API 13.0 (SDK 13.0 `nvEncodeAPI.h`) and `nvav1enc`'s `temporal-layers` | all (built on Linux and Windows) | LGPL-2.1-or-later; `nvEncodeAPI.h` MIT |
| `libva-static-library-and-header-copy.patch` | `va/meson.build` of libva 2.22.0: static libraries that follow `--default-library`, and the headers copied at setup | Linux | MIT |
| `glib-macos-no-pipe2.patch` | `glib/glib-unixprivate.h` of GLib 2.86.3: no `pipe2` on macOS, where the SDK declares it but older systems lack it | macOS | LGPL-2.1-or-later |
| `svt-av1-clang-cl-avx512.patch` | `Source/Lib/Codec/rd_cost.c` and `Source/Lib/ASM_AVX512/CMakeLists.txt` of SVT-AV1 4.3.1: the AVX-512 target features under clang-cl too, which CMake treats as MSVC and which defines no `__GNUC__` | all (fails to build only on Windows) | BSD-2-Clause and Alliance for Open Media Patent License 1.0 |

## License

Each patch is under the license of the file it modifies: GLib and
gst-plugins-bad are LGPL-2.1-or-later, libva is MIT, NVIDIA's
`nvEncodeAPI.h` in gst-plugins-bad is MIT (NVIDIA's notice in the file), and
SVT-AV1's `rd_cost.c` and `CMakeLists.txt` are BSD-2-Clause with the Alliance
for Open Media Patent License 1.0 (the notice in the files). The
patches are not under the `MIT OR Apache-2.0` license of the recipe's code, and
the source archive of a release carries them applied, together with the full
source they modify.

## Changing a patch

Edit the file in the tree the patch applies to, regenerate the diff with
`git diff` against the pristine file (for the monorepo the paths
`a/subprojects/...` and `b/subprojects/...`), keep the header, and bump
`RECIPE_REVISION` in `src/release.rs`: the patches are part of what a release
is built from, and editing one rebuilds the prefix on the next run. A new patch
is registered in `src/patches.rs` with the targets and the checkout it applies
to (for a subproject, the one it needs unpacked first); a test fails for a
patch file that is not registered.
