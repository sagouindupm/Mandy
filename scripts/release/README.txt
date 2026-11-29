VIctory S {VERSION}: quick start
==============================

VIctory S runs YOUR copy of an Xbox Series game on PC: its own engine with built-in
settings, Sagouindupm | VIctory's launcher, window and keyboard/mouse controls. No game
file is provided here: you need your own copy.

0. You need the COMPLETE copy of the game: game_scarlett_master.exe with all its archives
   next to it (shaders.rpf, levels.rpf and the other .rpf files, ~130 GB for v1.0.2.1), in its
   own folder (for example C:\Games\GTA6), not loose in Downloads.
1. Unzip this folder wherever you like (not in the game folder).
2. Double-click "VIctory S.exe".
3. Setup tab, "Prepare everything" button: the launcher finds the game
   (game_scarlett_master.exe from your copy), then translates the shaders with the engine's
   own settings (once). The engine itself is already included: nothing to compile.
4. Settings tab: console profile (Series S or X), picture size, DLSS (NVIDIA RTX: "Get
   NVIDIA's files"), frame generation, frame-rate cap, light estimate, mouse capture.
5. Play tab, PLAY button. After a few games, Setup, step 4, "Build" builds the pipelines
   your games recorded: the next games stutter less.

Keyboard and mouse: as on PC, with an on-foot and a driving mode. F (enter/exit a vehicle)
and V switch them; when a mission starts in a vehicle (the boat), press V. The window's
title shows the mode for a few seconds. A controller always works too.

Tips
- 32 GB of RAM or more is advised. Close your browser, Discord and other programs.
- NVIDIA card: NVIDIA Control Panel > Manage 3D settings > Shader Cache Size > Unlimited.
- Laptop: plug in the charger, and in Windows Settings > System > Display > Graphics set
  "VIctory S.exe" and engine\victory.exe to "High performance" (the NVIDIA card).

Frame generation (Settings, off by default, needs DLSS on): NVIDIA DLSS Frame Generation on
RTX 40/50, AMD FSR 3 frame generation (2x) on RTX 20/30. NVIDIA's files are fetched from
NVIDIA, AMD's from AMD's GitHub, when you ask for them (their licences don't let us ship them).

Something wrong? Send your log: Logs folder (sidebar), the newest partie_....log, attached
to your report.
- A CPU with AVX2 is required, and 64-bit Windows 10 or 11 with WebView2.

Contents
- VIctory S.exe              the launcher
- engine\victory.exe         the engine
- series-s\reglages.json     the launcher's settings
- series-s\framegen.ps1      fetches NVIDIA's DLSS and frame generation files from NVIDIA
- LICENSE                    GPL-3.0-or-later

Your settings, logs and screenshots: %LOCALAPPDATA%\Sagouindupm-S2
The engine's caches: %LOCALAPPDATA%\victory\cache-s2; saves: %LOCALAPPDATA%\victory\data
This project is not affiliated with the game's publisher or developer.

Credits: built on the VIctory family of projects (Marvisak/VIctory, fxceless, trustno1-coder,
readmet3xt-lab/foxhound, KyleS98/VIctory-Neo, avatarmanz, Vice-Tay and their contributors), GPL-3.0.
