# Sagouindupm | VIctory S

**The Xbox Series build of the title on a Windows PC, from your own copy of the game, tuned for small
PCs (made on an RTX 3050 8 GB, i5-12400F, 32 GB).** No game files are included.

VIctory S is our own build. It uses code from several builds of the VIctory family and takes ideas from
them, then changes them our way: one window (our title bar, nothing drawn over the picture), our
keyboard and mouse layout with a driving mode, a launcher that prepares everything, and settings chosen
from what players with similar PCs report.

## Download and play

1. Download `VIctory-S-<version>.zip` from [Releases](../../releases) and unzip it anywhere.
2. Start **VIctory S.exe**. It finds your copy of the game, checks it, and prepares the shaders.
3. Press **Play**.

In the launcher's left column you choose the engine the next game starts with:

| Engine | What it aims at |
|---|---|
| VIctory S | the reference: faithful picture (correct faces), scene at 1280x720, DLSS on RTX cards, our keyboard and mouse |
| VIctory XS | the lightest, for 4 GB cards: smaller textures, scene at 960x540 |
| VIctory M | speed on small PCs: ray-tracing passes left out |
| VIctory L | the fullest: FSR 3 frame generation, faster ray tracing |

Each engine keeps its own caches; your saves are shared. **Settings → Pipelines to prepare** builds
either the pipelines earlier games used (minutes) or all of them (hours, fewer stutters the first time a
place shows up, not a higher frame rate).

### Keyboard and mouse (VIctory S)

The game reads a controller only: the keyboard and mouse play one, and a real controller always works
alongside. **V** switches between on foot and driving. The window keeps the mouse while it is in
front; **F2** or Alt+Tab frees it, a click in the picture takes it back, and the title bar always works
(move, minimise, close).

## This repository

- `main`: the VIctory S engine (`apps/`, `crates/`) and the launcher (`launcher/`, Tauri).
- `engine/leger` (XS), `engine/performance` (M), `engine/communaute` (L): the sources of the other engines,
  as we changed them (`engine/equilibre`: built, not listed).
- `series-s/reglages.json`: the launcher's settings and the list of engines.
- `scripts/package-release.ps1`: builds everything and assembles the zip.

Build: Rust (`rust-toolchain.toml`), Visual Studio 2022 C++ tools, the Windows SDK, Node.js for the
launcher. `cargo build --release --locked -p victory` builds the engine;
`cd launcher && npm ci && npm run tauri build -- --no-bundle` builds the launcher.

## Credits

Built on the work of the VIctory family of projects and their contributors: Marvisak/VIctory,
trustno1-coder/VIctory-NVIDIA, KyleS98, readmet3xt-lab/foxhound, fxceless, avatarmanz, Vice-Tay,
DoubleGhosty, Maykzera, vix0e0e, WASDeKeys, Melow-code, Elijah Rosen, MMaddoux, Xiaobonor, and everyone credited in the commit history.

GPL-3.0-or-later, see [LICENSE](LICENSE).
