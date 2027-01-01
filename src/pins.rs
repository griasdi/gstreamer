//! What the build fetches and with which options: the tags, commits and
//! SHA-256 of every download, the plugins and the FFmpeg features. A change
//! here changes the binaries, so it comes with a new
//! [`crate::release::RECIPE_REVISION`] (and, since the prefix has to be built
//! again, [`crate::plan::BUILD_REVISION`] or another input of its stamp).

/// The GStreamer release: tag and the commit it must resolve to.
pub const GST_TAG: &str = "1.28.9";
pub const GST_COMMIT: &str = "3ced45da096032bdac8e0922faa492a079c3180e";
pub const GST_REPO: &str = "https://gitlab.freedesktop.org/gstreamer/gstreamer.git";
/// GStreamer's meson port of FFmpeg 7.1.1: the head of branch
/// `meson-7.1.1` that `subprojects/FFmpeg.wrap` names.
pub const FFMPEG_REPO: &str = "https://gitlab.freedesktop.org/gstreamer/meson-ports/ffmpeg.git";
pub const FFMPEG_COMMIT: &str = "cde7209117ec2be9da087b9e5f96d48450fdecd2";
/// orc at tag 0.4.42, the revision `subprojects/orc.wrap` names.
pub const ORC_COMMIT: &str = "141218e37a1da2ffa1f3f1c996092f61782f3235";
/// Build tools from PyPI, installed with `uv`.
pub const PYTHON: &str = "3.12";
pub const MESON: &str = "1.13.1";
pub const NINJA: &str = "1.13.2";
/// Lets meson's downloads use the operating system's certificate store; the
/// Python uv installs on Windows has no other.
pub const TRUSTSTORE: &str = "0.10.5";
/// CMake from PyPI, like meson and ninja; SVT-AV1 4.3.1 needs at least 3.16.
pub const CMAKE: &str = "4.5.2";
/// SVT-AV1 (svtav1enc), built with CMake into the prefix on every operating
/// system. A git clone checked against the commit, like the monorepo: the
/// forge's generated archives carry no stable SHA-256. Upstream moved to
/// GitHub with 4.3.1; the gitlab.com mirror stopped at 4.3.0.
pub const SVTAV1_REPO: &str = "https://github.com/AOMediaCodec/SVT-AV1.git";
pub const SVTAV1_TAG: &str = "v4.3.1";
pub const SVTAV1_COMMIT: &str = "462771f87694e959cc1d3f9addde23d7015662e3";
/// Runs its arguments as a command inside the MSVC environment, which meson
/// finds for itself (`mesonbuild/utils/vsenv.py` of meson 1.13.1); CMake
/// needs it on Windows the same way meson's `--vsenv` does. `setup_vsenv`
/// runs meson's own command to capture the environment, which must be set
/// first, as `python -m mesonbuild.mesonmain` (`set_meson_command`).
pub const VSENV_RUN: &str = "import subprocess, sys\n\
                         import mesonbuild.mesonmain\n\
                         from mesonbuild.utils.universal import set_meson_command\n\
                         from mesonbuild.utils.vsenv import setup_vsenv\n\
                         set_meson_command(mesonbuild.mesonmain.__file__)\n\
                         setup_vsenv(True)\n\
                         sys.exit(subprocess.call(sys.argv[1:]))\n";
/// Stands for the build tools' Python in a planned machine file.
pub const PYTHON_PLACEHOLDER: &str = "@GRIASDI_TOOLS_PYTHON@";

/// A pinned download.
pub struct Download {
    pub url: &'static str,
    pub sha256: &'static str,
    /// The directory the archive unpacks to.
    pub dir: &'static str,
}

pub const NASM_SOURCE: Download = Download {
    url: "https://www.nasm.us/pub/nasm/releasebuilds/3.02/nasm-3.02.tar.xz",
    sha256: "87336eba53b4acfe917424ab5d500d2b0054d9f5148d35c2273ccf2cfb712f0d",
    dir: "nasm-3.02",
};
pub const NASM_WIN64: Download = Download {
    url: "https://www.nasm.us/pub/nasm/releasebuilds/3.02/win64/nasm-3.02-win64.zip",
    sha256: "161d0bfaff53c2f9e9f3e69fd0672323ebabafd1268976a5cec11be92a19aee7",
    dir: "nasm-3.02",
};
pub const DAV1D: Download = Download {
    url: "https://download.videolan.org/pub/videolan/dav1d/1.6.0/dav1d-1.6.0.tar.xz",
    sha256: "bf6e056c1260cd0de03bacc41a49c738809750c7c3544ec2629070dc512562b7",
    dir: "dav1d-1.6.0",
};
pub const PKGCONF: Download = Download {
    url: "https://distfiles.ariadne.space/pkgconf/pkgconf-3.0.12.tar.xz",
    sha256: "0f97be8a3e716e5fb8b9269dc66585a5904a51e85086c160d37d4d5f7cd1c2df",
    dir: "pkgconf-3.0.12",
};
/// LLVM's Windows release, for clang-cl: FFmpeg, SVT-AV1 and the libopus of
/// griasdi's voice are compiled with it on Windows. cl.exe rejects GNU
/// inline assembly, which turns off FFmpeg's x86 VP9 range decoder. The Visual
/// Studio component is not installed on the build machines, so the compiler is
/// a pinned download like nasm. 23.1.8 was released without an archive for
/// x86_64 Windows, so 23.1.7 is the newest that fits.
pub const LLVM_WIN64: Download = Download {
    url: "https://github.com/llvm/llvm-project/releases/download/llvmorg-23.1.7/clang+llvm-23.1.7-x86_64-pc-windows-msvc.tar.xz",
    sha256: "3e54d03209f260e806a303304766ce1c8451b931f846fbfb94938416c632eac0",
    dir: "clang+llvm-23.1.7-x86_64-pc-windows-msvc",
};
/// libopus for griasdi's voice engine, which calls it directly
/// (`opusic-sys` without its bundled copy). 1.6.1 because `opusic-sys`
/// 0.7.5's bindings are generated against its bundled 1.6.1. GStreamer's
/// `opus` plugin keeps the monorepo's own `opus.wrap`.
pub const OPUS: Download = Download {
    url: "https://downloads.xiph.org/releases/opus/opus-1.6.1.tar.gz",
    sha256: "6ffcb593207be92584df15b32466ed64bbec99109f007c82205f0194572411a1",
    dir: "opus-1.6.1",
};

/// The targets GStreamer is built for.
pub const TARGETS: [&str; 4] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-pc-windows-msvc",
    "aarch64-apple-darwin",
];

/// The plugins the player and screen sharing need on every platform, by
/// plugin name (`gst<name>.dll`, `libgst<name>.dylib`): the ones the player
/// pipelines use (`crates/griasdi-desktop/src/pipeline.rs` of griasdi) and
/// screen sharing needs. Linux links them into gst-full; the runtime of a
/// Windows or macOS release carries their files (`stage.rs`). dav1d is not
/// among them: its decoder is linked into the app (`gst-plugin-dav1d`).
pub const PLUGINS: [&str; 21] = [
    // queue, typefind, identity; the typefinders decodebin3 relies on.
    "coreelements",
    "typefindfunctions",
    // appsrc (the bytes Rust fetched), appsink (the frames for iced).
    "app",
    // decodebin3, parsebin.
    "playback",
    "pbtypes",
    "videoconvertscale",
    "audioconvert",
    "audioresample",
    "volume",
    // autoaudiosink.
    "autodetect",
    // MP4 (H.264, AAC, AV1) and WebM (VP9, Opus, AV1).
    "isomp4",
    "matroska",
    "audioparsers",
    // scaletempo, so speed changes keep the pitch.
    "audiofx",
    // tsdemux for live streams (HLS segments are MPEG-TS).
    "mpegtsdemux",
    "videoparsersbad",
    "opus",
    // avdec_vp9, avdec_aac, avdec_mjpeg: the LGPL FFmpeg of the prefix; no H.264
    // decoder (griasdi plays H.264 only through the system's or the graphics
    // card's decoder).
    "libav",
    // The screen share's test sources and frame rate (`griasdi-screen`).
    "audiotestsrc",
    "videotestsrc",
    "videorate",
];

/// Screen sharing's encoders on Linux and Windows (macOS carries only svtav1,
/// see [`MACOS_PLUGINS`]; it has no NVIDIA encoder): svtav1enc and nvav1enc,
/// which loads the NVIDIA driver at run time.
pub const SCREEN_PLUGINS: [&str; 2] = ["svtav1", "nvcodec"];

/// The audio sinks `autoaudiosink` picks from on Windows, the screen capture
/// source (`d3d11screencapturesrc`), the capture devices (`mfvideosrc`), and
/// the AMD and Intel AV1 encoders (`amfav1enc`, `qsvav1enc`); besides
/// [`PLUGINS`] and [`SCREEN_PLUGINS`].
pub const WINDOWS_PLUGINS: [&str; 6] = [
    "wasapi2",
    "directsound",
    "d3d11",
    "amfcodec",
    "qsv",
    "mediafoundation",
];
/// The audio sink, the capture devices (`avfvideosrc`) and the screen share's
/// encoder (`svtav1enc`) on macOS, besides [`PLUGINS`].
pub const MACOS_PLUGINS: [&str; 3] = ["osxaudio", "svtav1", "applemedia"];

/// The FFmpeg components gst-libav uses; every other FFmpeg feature is off.
pub const FFMPEG_OPTIONS: [&str; 17] = [
    "avcodec=enabled",
    "avformat=enabled",
    "avfilter=enabled",
    "avutil=enabled",
    "avdevice=disabled",
    "swresample=disabled",
    "swscale=disabled",
    "postproc=disabled",
    "ffmpeg=disabled",
    "ffplay=disabled",
    "ffprobe=disabled",
    "vp9_decoder=enabled",
    "aac_decoder=enabled",
    // `avdec_mjpeg`, for capture devices that send their large modes as MJPEG.
    // The FFmpeg meson port selects `blockdsp hpeldsp exif idctdsp jpegtables`
    // by itself (`subprojects/FFmpeg/depgraph.py`).
    "mjpeg_decoder=enabled",
    // What the VP9 decoder selects; with every automatic feature off they
    // are not pulled in on their own and the decoder would be dropped.
    "vp9_parser=enabled",
    "vp9_superframe_split_bsf=enabled",
    "gpl=disabled",
];

/// The value meson's git wraps are rewritten to, and checked against after
/// the download.
pub const GIT_WRAPS: [(&str, &str, &str); 2] = [
    ("FFmpeg.wrap", "FFmpeg", FFMPEG_COMMIT),
    ("orc.wrap", "orc", ORC_COMMIT),
];
