# Iresus Launcher

**A small, fast, good-looking desktop launcher for community PC ports of the Xbox Series build of a certain open-world crime game.**
It keeps every port in one list, downloads ports from GitHub for you (for **CNF/larp**: the right build for your AMD or NVIDIA GPU), asks you before updating anything, and starts the game.
It is written in Rust with [eframe / egui](https://github.com/emilk/egui) and ships as a single Windows executable.

> **Version 1.0.0**
>
> **This project contains no game files, no game code and no game assets.** You need your own legally obtained copy of the game. Iresus Launcher is not affiliated with, endorsed by or sponsored by the game's developer or publisher, by AMD, by NVIDIA, or by any of the port authors.

---

## Table of contents

1. [What it does](#what-it-does)
2. [Requirements](#requirements)
3. [Quick start](#quick-start)
4. [The ports](#the-ports)
5. [How a launch works](#how-a-launch-works)
   - [CNF/larp mode](#cnflarp-mode)
   - [Executable mode (Iresus)](#executable-mode-iresus)
   - [Repository mode](#repository-mode)
6. [Game file verification (SHA-256)](#game-file-verification-sha-256)
7. [Updates](#updates)
   - [CNF/larp](#cnflarp)
   - [Port repositories](#port-repositories)
   - [The launcher itself](#the-launcher-itself)
8. [Settings reference](#settings-reference)
9. [The little character](#the-little-character)
10. [The window](#the-window)
11. [Files and folders](#files-and-folders)
12. [Configuration file](#configuration-file)
13. [Building from source](#building-from-source)
14. [Customising](#customising)
15. [Troubleshooting](#troubleshooting)
16. [Security and privacy](#security-and-privacy)
17. [Known limitations](#known-limitations)
18. [Roadmap](#roadmap)
19. [Legal](#legal)

---

## What it does

- **One list for every port.** Pick a port from the drop-down: its name, the GPU vendor logo(s) it targets (AMD, NVIDIA or both) and a *Stable* / *Unstable* badge are shown. More ports are added over time.
- **Downloads CNF/larp for you.** It reads the releases of [`gamingwithhomie/larp`](https://github.com/gamingwithhomie/larp), picks the Windows **FULL** zip that matches your GPU (NVIDIA or AMD), downloads it, checks its SHA-256 when GitHub provides one and unpacks it next to the launcher. No `git`, no manual unzipping, no `configure.cmd`.
- **Starts CNF/larp the right way.** It writes `game-dir.txt` from the game folder you chose and runs `series-x.cmd` or `series-s.cmd` depending on your video memory.
- **Asks before updating.** Before each CNF/larp launch it checks for a newer release. If there is one, **you decide** whether to install it or keep the version you have. Your `options.ini` and `controls.ini` are never overwritten.
- **Checks its own version.** At startup it looks at the latest GitHub release of the launcher and offers to open the download page when a newer one exists.
- **Plain executable mode.** Ports that are not tied to a repository (Iresus) are started like any other program, with display arguments (`-fullscreen`, `-borderless`, `-windowed`, `-width=…`, `-height=…`) plus anything you add.
- **Latest news and system info.** The home screen shows the latest item of the community port tracker and your GPU, video memory and RAM.
- **A light and a dark theme**, a custom title font, an animated banner, and an optional doodle character that walks around the window.
- **Stays out of your way.** Settings are saved in a small JSON file next to the executable. Nothing is installed, nothing is written to the registry.

## Requirements

| | |
|---|---|
| OS | Windows 10 (build 17063 or later) or Windows 11, 64-bit |
| Game | Your **own** copy of the game's Xbox Series build (a dump), unpacked in a folder that contains `game_scarlett_master.exe`, the `.rpf` archives and `data\ttdb\graphics\ttdb_graphics.ttpf` |
| GPU | CNF/larp: NVIDIA or AMD Radeon with Direct3D 12 |
| Network | Needed to download CNF/larp, to check for updates and to load the news. The launcher works offline for everything else |
| Tools used by the launcher | `tar.exe` (unpacks the downloaded zip), `certutil.exe` (computes SHA-256 values) and `powershell.exe` (system info, the NVIDIA shader heap button). All three are part of a normal Windows 10/11 installation |
| To *play* CNF/larp | Nothing else to install: the FULL zip contains everything (`bin\larp.exe`, DLSS, FSR, shaders). **Read the [CNF/larp documentation](https://github.com/gamingwithhomie/larp) for crashes and tuning** |

## Quick start

1. Download the latest `iresus-launcher.exe` from the [Releases](#the-launcher-itself) page and put it in a folder of its own, for example `C:\Games\Iresus Launcher\`.
2. Start it. The window opens on the home screen.
3. Pick a port in the drop-down, for example **CNF/larp**.
4. Click the **gear** button to open the settings.
5. Under **CNF/larp · files**, click **Browse** and select your **game folder**, the one that holds `game_scarlett_master.exe`. A red line tells you if the exe is not in the folder you picked.
6. *(NVIDIA, once)* Under **CNF/larp · build**, click **Apply NVIDIA shader heap fix (admin)** after the first download and accept the Windows prompt. See [Troubleshooting](#troubleshooting).
7. Click **Play**.
   - If CNF/larp has not been downloaded yet, the launcher downloads it first, then continues.
   - **Wait for the shader compilation counter at the top of the game window to reach 100 %.** Keyboard, mouse and controller input are held until it is done. The first start takes a while.

The **Stop** button appears while the game runs and ends the game's whole process tree.

## The ports

The list is built into the launcher and grows as ports are added (see [Customising](#customising)). The *Source* column is the default download source; for ports tied to a GitHub repository you can change or clear it in the settings.

| Port | GPU | Badge | Source |
|---|---|---|---|
| CNF/larp | AMD + NVIDIA | Stable | https://github.com/gamingwithhomie/larp (GitHub releases) |
| Iresus | AMD + NVIDIA | Unstable | *(coming soon: until then you select its exe)* |

The *Stable* / *Unstable* badge is the launcher author's own label, not a statement by the port's author.

**CNF/larp** ships two builds: an **NVIDIA** one (also used for Linux/Proton, which this launcher does not handle) and an **AMD Radeon** one, published as a separate release. The launcher picks the one that fits your GPU, or the one you force in the settings.

## How a launch works

When you click **Play** the launcher looks at the selected port.

### CNF/larp mode

```
Play
 │
 ├─ game folder not set / game_scarlett_master.exe not in it ─► settings open, nothing starts
 │
 ├─ build for your GPU not downloaded yet ─► find release → download → verify → unpack ─┐
 │                                                                                      │
 ▼                                                                                      │
 ask GitHub for the newest release with a FULL zip for your GPU  ◄──────────────────────┘ (skipped after a fresh download)
 │
 ├─ different from the installed one ─► "Install new version" / "Keep current version"
 │                                          │ install: download again, then continue
 │                                          ▼ keep: continue
 ▼
 write repos\larp-<gpu>\game-dir.txt = your game folder
 │
 ▼
 repos\larp-<gpu>\series-x.cmd  or  series-s.cmd      (environment: LARP_DISPLAY_MODE, LARP_RESOLUTION)
```

- **GPU build.** *Auto* uses NVIDIA if any NVIDIA GPU is present (so a laptop with an AMD iGPU and an NVIDIA card gets the NVIDIA build), else AMD if an AMD GPU is present, else NVIDIA. You can force NVIDIA or AMD in the settings.
- **Profile.** *Auto* uses `series-x.cmd` when the GPU of the chosen vendor reports 16 GB of video memory or more, and `series-s.cmd` otherwise. You can force either one.
- **Display.** The mode of the settings is passed as `LARP_DISPLAY_MODE` (`fullscreen`, `borderless`, `windowed`). The resolution is passed as `LARP_RESOLUTION` **only** for the sizes CNF/larp accepts cleanly: 2560×1440, 1920×1080, 1664×936 and 1280×720. Any other size is not passed.
- **Launch arguments** of the settings are not used in this mode. Fine tuning is done through CNF/larp's own `options.ini`, `controls.ini` and `LARP_*` variables.
- No SHA-256 check of the game file is done in this mode.
- The console window of the `.cmd` is hidden. Read `repos\larp-<gpu>\logs\` if something goes wrong.

### Executable mode (Iresus)

Used when the GitHub field of the selected port is empty.

The file selected in the settings is started directly, from the **game directory** you chose (or from the exe's own folder), with:

```
-fullscreen | -borderless | -windowed     (the mode of the settings)
-width=<w>  -height=<h>                   (the resolution of the settings)
<your launch arguments>
```

No SHA-256 check is done in this mode, because the file is the port's own program and not the game's executable.

### Repository mode

Kept for custom setups: if you type a GitHub link into the **GitHub repository** field of **Iresus**, the launcher downloads that repository as a zip into `repos\<owner>-<repo>\` and runs the first of `scripts/play-nvidia.ps1`, `scripts/play.ps1`, `scripts/play-foxhound.ps1` that it finds:

```
powershell -NoProfile -ExecutionPolicy Bypass -File <repo>\scripts\play-….ps1 -Exe <your game exe> <launch arguments>
```

In this mode the file you select is the game's executable and its SHA-256 is verified before every launch (see below). The display mode and resolution of the settings are not passed. Updates are compared by commit.

## Game file verification (SHA-256)

Applies to [repository mode](#repository-mode) only. Before **every** launch the launcher computes the SHA-256 of the selected game executable (with Windows' `certutil`) and compares it with:

```
e95020b2fa4a721db3df59fdecf75621730ac559d8835252f6c3b658d5a08993
```

- **Match:** the script is started.
- **No match:** nothing starts. A dialog shows the expected and the found value.
- **The hash cannot be computed** (file locked, `certutil` missing): an error dialog explains why and nothing is started.

The same `certutil` is used to verify the **CNF/larp zip** against the SHA-256 that GitHub lists for the release file (when GitHub provides one). A zip that does not match is deleted and the download is reported as corrupted.

To change the expected game hash, edit the constant `GAME_EXE_SHA256` in `src/main.rs` and rebuild.

## Updates

### CNF/larp

"The version" of CNF/larp is the **tag and file name of the newest release that has a Windows FULL zip for your GPU**. The launcher stores it in `repos\larp-nvidia.tag` or `repos\larp-amd.tag` after a download.

Because the NVIDIA build lives in the *Stable* release and the AMD build in a separate *AMD Radeon [Test]* pre-release, the launcher reads the **whole list of releases** (newest first) rather than only "latest".

Before each launch:

- **Same release:** the launch continues silently.
- **Different release:** a dialog asks *Install new version* or *Keep current version*. Nothing is replaced without your answer. You are asked again at the next launch if you keep.
- **GitHub unreachable or rate-limited:** no question is asked.

An update **overwrites files but never deletes anything**, and it **keeps** your `options.ini`, `controls.ini` and `game-dir.txt`. `cache\` and `data\` (shader cache and saves) are not part of the zip and stay untouched. Some CNF/larp releases recompile all shaders on the first launch: the notes of each release say so.

The **Download** / **Update** button in the settings does the same download on demand, without launching.

### Port repositories

For [repository mode](#repository-mode), "the version of a repository" is the newest **commit of its default branch**, recorded in `repos\<owner>-<repo>.sha`. A different commit shows the same *Install / Keep* dialog.

### The launcher itself

At startup the launcher asks GitHub for the **latest release** of its own repository and compares the release tag with its version (`1.0.0`). Tags such as `v1.1.0` and `1.1.0` are both understood.

- A newer release opens a small dialog with **Open download page** and **Later**.
- **Settings → About** shows the version and has a **Check for updates** button.

This check is switched off until you tell the launcher where its releases live. In `src/main.rs`:

```rust
const LAUNCHER_VERSION: &str = "1.0.0";
const LAUNCHER_REPO: &str = "https://github.com/impatient13/Iresus-Launcher";
```

Keep `version = "1.0.0"` in `Cargo.toml` equal to `LAUNCHER_VERSION`, and tag releases as `v1.0.0`, `v1.1.0`, … (semantic versioning). The launcher never replaces itself: it only opens the release page.

## Settings reference

Open them with the gear button. Changes are kept in memory and written when you leave the launcher or start the game; the checkboxes that matter immediately are saved at once.

### «CNF/larp» · files

| Field | Meaning |
|---|---|
| Game folder | Your unpacked game folder, the one that contains `game_scarlett_master.exe`. Written to `game-dir.txt` at every launch |
| GitHub repository | Where releases are read from. Default `https://github.com/gamingwithhomie/larp` |
| Download / Update | Downloads the build for your GPU now. The text next to it shows progress and results |

### «CNF/larp» · build

| Setting | Meaning |
|---|---|
| GPU build to download | **Auto**, **NVIDIA** or **AMD**. The line below shows the GPUs found and the build in use |
| Profile (VRAM) | **Auto**, **Series X (16 GB+)** or **Series S (8-12 GB)**. Chooses `series-x.cmd` or `series-s.cmd` |
| Apply NVIDIA shader heap fix (admin) | NVIDIA only. Runs `larp.exe nv-profile --mb 2048` (11 GB VRAM or more) or `--mb 1024` (less) through a Windows administrator prompt. Needs the NVIDIA build to be downloaded. Do it once |

### «Iresus» · files

| Field | Meaning |
|---|---|
| Executable | The port's exe (executable mode), or your `game_scarlett_master.exe` if you set a repository |
| Game directory | Working directory for executable mode |
| GitHub repository | `https://github.com/owner/repo`. Empty = executable mode |
| Download / Update | Downloads the repository now |

Paths inside the launcher's folder are stored relative to it, so you can move the whole folder.

### Display

| Setting | Meaning |
|---|---|
| Mode | Fullscreen, Borderless or Windowed. Used by CNF/larp (as `LARP_DISPLAY_MODE`) and by executable mode |
| Resolution | Width × height, 640×480 up to 7680×4320. Executable mode, and CNF/larp for 2560×1440, 1920×1080, 1664×936 and 1280×720 only |

### Launch

| Setting | Meaning |
|---|---|
| Launch arguments | Executable mode: appended after the display arguments. Repository mode: handed to the script. Not used by CNF/larp |
| Close launcher when the game starts | Closes the launcher right after a successful start |

### Appearance

| Setting | Meaning |
|---|---|
| Theme | System, Light or Dark |
| Show the little character | Turns the doodle character on or off. **Off by default** |

### About

The launcher's version and a *Check for updates* button.

## The little character

A hand-drawn doodle lives on the home screen when you turn it on. It is **off by default**.

- **Drawn with your own art.** Its head, torso, arm, leg and boot are cut from a hand-drawn part sheet. The arms and legs bend smoothly at the elbows and knees.
- **No expressions.** It has two scribbled eyes that follow the mouse pointer and blink, and a mouth that is only a straight stroke.
- **Organic movement.** Walk, run, sneak, heavy walk and bouncy walk cycles with planted feet (no skating), a body that dips and rises with each step, arms that swing against the legs, and gentle idle sway and breathing.
- **Things it does.** Sit, sleep, wave, dance, stretch, look around, push, peek, bend, place, cheer, snicker and hop. It can knock a letter off the big title and put it back, or pick up the GPU logo from the port picker and hide it for a while.
- **Cheap when off.** Switched off, it is neither updated nor drawn, and a letter or logo it was holding goes straight back.

The pictures are embedded in the executable (`src/assets/mascot_*.png`). They are drawn at two texture pixels per screen pixel for a character height of 116 px; if you change `MASCOT_H` the pictures scale with it.

## The window

- Borderless, 1280 × 720 (logical pixels), fixed size.
- A custom title bar: drag it to move the window, with minimise and close buttons.
- **Slightly rounded corners** (7 px), applied on Windows with a rounded window region.
- A slowly drifting banner (one image for each theme), floating particles and glass-style cards.

## Files and folders

Next to the executable:

```
iresus-launcher.exe
launcher_config.json        settings (created on first exit)
repos\
  larp-nvidia\              CNF/larp, NVIDIA build (unpacked FULL zip)
    bin\larp.exe
    series-x.cmd  series-s.cmd
    options.ini  controls.ini  game-dir.txt
    cache\  data\  logs\    shader cache, saves, logs (created by the game)
  larp-nvidia.tag           release tag | zip name that copy was taken from
  larp-amd\                 CNF/larp, AMD build
  larp-amd.tag
  <owner>-<repo>\           an unpacked repository (repository mode only)
  <owner>-<repo>.sha        the commit that copy was taken from
```

In the source tree:

```
Cargo.toml
iresus.png                  application logo (embedded)
src\
  main.rs                   the whole launcher
  assets\
    amd_logo.png            GPU vendor logos
    nvidia_logo.png
    gta_banner_dark.jpg     banner for the dark theme
    gta_banner_light.jpg    banner for the light theme
    title.ttf               font of the big title (Anton)
    mascot_head.png         the doodle's body parts
    mascot_torso.png
    mascot_arm.png
    mascot_leg.png
    mascot_foot.png
```

All assets are compiled into the executable with `include_bytes!`.

## Configuration file

`launcher_config.json` is plain JSON. Missing fields fall back to their defaults, so old files keep working after an update.

| Field | Type | Default | Meaning |
|---|---|---|---|
| `game_exe` | string | `""` | Legacy single-exe field. Kept for compatibility, ignored |
| `port_exes` | string[] | `""` per port | Executable per port, parallel to the port list |
| `port_dirs` | string[] | `""` per port | Game directory per port. For CNF/larp (index 0) this is the **game folder** |
| `port_repos` | string[] | see [the ports](#the-ports) | GitHub repository per port |
| `selected_port` | number | `0` | Index of the selected port in the list (currently `0` = CNF/larp, `1` = Iresus) |
| `cnf_vendor` | number | `0` | CNF/larp build: `0` auto, `1` NVIDIA, `2` AMD |
| `cnf_console` | number | `0` | CNF/larp profile: `0` auto by VRAM, `1` Series X, `2` Series S |
| `mode` | string | `Fullscreen` | `Fullscreen`, `Borderless` or `Windowed` |
| `theme` | string | `System` | `System`, `Light` or `Dark` |
| `width`, `height` | number | `1920`, `1080` | Resolution |
| `extra_args` | string | `""` | Launch arguments |
| `close_on_launch` | bool | `false` | Close the launcher after starting the game |
| `show_mascot` | bool | `false` | Show the doodle character |
| `ports_rev` | number | `2` | Layout version of the port list (used for migrations; bumped whenever ports are removed or inserted before existing ones) |

A config written by an older launcher (the ten-port list) is migrated automatically: Iresus keeps its exe and directory, and an exe you had selected for a repository port gives the CNF/larp game folder. Delete the file to start from scratch.

## Building from source

1. Install [Rust](https://rustup.rs) (stable) and the Visual Studio Build Tools with the C++ workload.
2. Get the sources, keeping the layout above (including `iresus.png` in the project root).
3. Set `version = "1.0.0"` in `Cargo.toml`.
4. Build:

```powershell
cargo run                  # debug build, with a console window
cargo build --release      # optimised build in target\release\
```

The release build hides the console (`windows_subsystem = "windows"`).

Main dependencies (see `Cargo.toml` for the exact versions): `eframe` / `egui` (window and UI), `serde` and `serde_json` (settings and GitHub answers), `ureq` (HTTP), `image` (decoding the embedded pictures), `rfd` (file dialogs).

## Customising

| I want to… | Edit… |
|---|---|
| Add or reorder ports | `default_ports()`; if you insert a port **before** existing ones, bump `PORTS_REV` and add a migration in `load_config` |
| Change the CNF/larp source | `CNF_REPO` (default for the settings field) |
| Change which zip is picked from a release | the name test in `find_cnf_asset()` (`windows`, `nvidia` / `amd`, `full`) |
| Change the VRAM limit between Series X and S | `cnf_script_name()` (15 GB) |
| Change the expected game hash | `GAME_EXE_SHA256` |
| Set the launcher's own release source | `LAUNCHER_REPO` and `LAUNCHER_VERSION` |
| Change the window corner radius | the `7.0` in `round_window()` |
| Make the character bigger or smaller | `MASCOT_H` |
| Change the banners, logos or font | the files in `src/assets/` |
| Change the news source | `TRACKER_URL` |

## Troubleshooting

**"Select your game folder" / "game_scarlett_master.exe not found in this folder".**
CNF/larp needs the folder of your unpacked game, the one that directly contains `game_scarlett_master.exe`. Pick that folder, not its parent.

**"No Windows NVIDIA/AMD FULL zip found in the releases".**
The release list has no zip whose name contains `windows`, the vendor and `FULL`. Change the GPU build in the settings, or download the zip by hand from the project's [releases](https://github.com/gamingwithhomie/larp/releases) and unpack it into `repos\larp-nvidia\` (or `larp-amd`) so that `bin\larp.exe` is there.

**The game closes after the loading screen with `exit -2005270523` (NVIDIA).**
The driver's shader heap is too small. Click **Apply NVIDIA shader heap fix (admin)** in the settings (once) and accept the prompt, then start again.

**Crash on AMD (`exit -1073741819`), `WaterTarget`, texture-database errors, other exit codes.**
These are CNF/larp issues: see its [troubleshooting guide](https://github.com/gamingwithhomie/larp/blob/main/docs/troubleshooting-and-crashes.md). After updating the GPU driver or CNF/larp, deleting `repos\larp-<gpu>\cache\` may be advised there. Saves live in `data\` and are not touched by deleting `cache\`.

**Laptop with two GPUs: wrong GPU used.**
In Windows *Settings → System → Display → Graphics*, add `repos\larp-<gpu>\bin\larp.exe` and set it to *High performance*.

**Nothing responds to the keyboard, mouse or controller at the start.**
CNF/larp holds input until its shader compilation counter reaches 100 %. Wait for it.

**"Download failed" / "Cannot reach GitHub".**
Check the connection and the link (`https://github.com/owner/repo`). GitHub's anonymous API allows about 60 requests per hour per IP address; the launcher makes one or two per launch.

**"The downloaded zip does not match its SHA-256".**
The download was cut or corrupted. Press **Update** to download it again.

**"tar.exe not found" or unpacking failed.**
`tar.exe` ships with Windows 10 build 17063 and later. On older systems, update Windows or unpack the zip into `repos\larp-<gpu>\` yourself.

**"CNF files missing, press Update in settings".**
`series-x.cmd` / `series-s.cmd` is not in `repos\larp-<gpu>\`. Press **Update** (or **Download**) in the settings.

**"No play script in the repository".** *(repository mode)*
The repository has none of the scripts the launcher knows. Clear the GitHub field and use executable mode.

**"Wrong game file" / SHA-256 mismatch.** *(repository mode)*
The selected file is not the build the launcher expects. Select `game_scarlett_master.exe` from the intended build, or re-copy it.

**The window corners look square.**
The launcher rounds them a moment after the window opens. If another program renames the window or the system blocks the call, the corners simply stay square.

**I turned the character off and a title letter was missing.**
It is put back at once. If not, restart the launcher.

## Security and privacy

- The launcher downloads a **zip with a program (`larp.exe`) and scripts** from the GitHub releases you configure and **runs its `.cmd` file**. Only configure sources you trust. The SHA-256 check only proves that the zip is the one GitHub lists, not that its content is harmless.
- In repository mode it also **runs the repository's PowerShell script** with `-ExecutionPolicy Bypass`.
- The SHA-256 check of the *game file* (repository mode) does not vouch for any port's code.
- The **NVIDIA shader heap** button starts `larp.exe nv-profile` with administrator rights, after a Windows prompt that you have to accept.
- The launcher talks to `github.com`, `api.github.com`, `codeload.github.com`, GitHub's release file hosts (for example `objects.githubusercontent.com`) and the community tracker `portwatch-vi.xyz`. It sends no personal data; the only identifying information is the user-agent `IresusLauncher/<version>`.
- It reads your GPU name, video memory and RAM through PowerShell to show them on the home screen and to choose the CNF/larp build. They stay on your PC.

## Known limitations

- Windows only. The Linux/Proton build of CNF/larp is not handled.
- CNF/larp: the launcher does not edit `options.ini`, `controls.ini` or `launch.ps1`. The launch arguments field is not used.
- CNF/larp: only the display mode and 4 resolutions are passed on, as environment variables. If `launch.ps1` sets the same variable itself, its value wins.
- CNF/larp: the profile (Series X / S) and the shader heap size are chosen from the VRAM Windows reports, which can be wrong on some systems. Use the manual setting then.
- CNF/larp: no SHA-256 check of the game file is done.
- Release matching relies on file names containing `windows`, `nvidia` or `amd`, and `full`. A renamed release asset needs a change in `find_cnf_asset()`.
- Repository mode: updates are compared by commit, not by release, so every commit counts as a new version, and the display settings are not passed to the script.
- The launcher's own update is a notification: it opens the release page and does not replace itself.
- The window corners are not anti-aliased.

## Roadmap

- Fill in the **Iresus** port's repository when it is published.
- Optionally let the update question remember its answer for a port.
- Optional game hash check for CNF/larp.
- Walk cycle and poses taken from the character's turnaround sheets (front, three-quarter, side, back, standing and sitting).

## Legal

- No game files, code or assets are included in or downloaded by this launcher. The ports it can start are third-party projects that ask you for your own legally obtained copy of the game. Follow the law of your country and the terms of the game.
- All trademarks belong to their owners.
- Add the licence of your choice here (for example MIT or GPL-3.0). The third-party projects keep their own licences.
