# Iresus Launcher

**A small, fast, good-looking desktop launcher for community PC ports of the Xbox Series build of a certain open-world crime game.**
It keeps every port in one list, downloads each port's GitHub repository for you, checks that your game file is the genuine one, asks you before updating anything, and starts the game with the port's own scripts.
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
   - [Repository mode](#repository-mode)
   - [Executable mode](#executable-mode)
6. [Game file verification (SHA-256)](#game-file-verification-sha-256)
7. [Updates](#updates)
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

- **One list for every port.** Pick a port from the drop-down: its name, the GPU vendor logo(s) it targets (AMD, NVIDIA or both) and a *Stable* / *Unstable* badge are shown.
- **Downloads the port for you.** Each port can be tied to its GitHub repository. The launcher downloads the repository as a zip, unpacks it next to itself and starts the game from those files. No `git`, no manual unzipping.
- **Asks before updating.** Before each launch it checks whether the repository has a newer version. If it has, **you decide** whether to install the new version or stay on the one you have.
- **Verifies your game file.** Before every launch it computes the SHA-256 of the game executable and compares it with the expected value. If it does not match, nothing starts and you get a clear error.
- **Checks its own version.** At startup it looks at the latest GitHub release of the launcher and offers to open the download page when a newer one exists.
- **Plain executable mode.** Ports that are not tied to a repository are started like any other program, with display arguments (`-fullscreen`, `-borderless`, `-windowed`, `-width=…`, `-height=…`) plus anything you add.
- **Latest news and system info.** The home screen shows the latest item of the community port tracker and your GPU, video memory and RAM.
- **A light and a dark theme**, a custom title font, an animated banner, and an optional doodle character that walks around the window.
- **Stays out of your way.** Settings are saved in a small JSON file next to the executable. Nothing is installed, nothing is written to the registry.

## Requirements

| | |
|---|---|
| OS | Windows 10 (build 17063 or later) or Windows 11, 64-bit |
| Game | Your **own** copy of the game's Xbox Series build (a dump), containing `game_scarlett_master.exe`. The expected build is the one whose executable has the SHA-256 shown [below](#game-file-verification-sha-256) |
| Network | Needed to download a port, to check for updates and to load the news. The launcher works offline for everything else |
| Tools used by the launcher | `tar.exe` (unpacks the downloaded zip), `certutil.exe` (computes the SHA-256) and `powershell.exe` (runs the port's script). All three are part of a normal Windows 10/11 installation |
| To *play* a port from its repository | Whatever that port asks for. The VIctory-based ports build themselves the first time you start them, which needs [Rust](https://rustup.rs) and the Visual Studio **Build Tools** with the "Desktop development with C++" workload, a Direct3D 12 GPU, and a lot of RAM. **Read the README of the port you choose.** |

## Quick start

1. Download the latest `iresus-launcher.exe` from the [Releases](#the-launcher-itself) page and put it in a folder of its own, for example `C:\Games\Iresus Launcher\`.
2. Start it. The window opens on the home screen.
3. Pick a port in the drop-down.
4. Click the **gear** button to open the settings.
5. Under **files**, click the browse button of the first field and select `game_scarlett_master.exe` from your own dump.
6. Click **Play**.
   - If the port is tied to a GitHub repository that has not been downloaded yet, the launcher downloads it first (a few seconds, about 10 MB), then continues.
   - The launcher then checks for a newer version, verifies the SHA-256 of your game file and starts the port's script.
   - The first start of a VIctory-based port compiles the translation layer. That takes several minutes and opens a console window. It is normal.

The **Stop** button appears while the game runs and ends the game's whole process tree.

## The ports

The list is built into the launcher. The *repository* column is the default GitHub link; you can change or clear it in the settings.

| Port | GPU | Badge | Repository |
|---|---|---|---|
| VIctory-NVIDIA | NVIDIA | Stable | https://github.com/trustno1-coder/VIctory-NVIDIA |
| AvatarManz | AMD | Stable | *(none yet: set it in the settings)* |
| DexNom | AMD | Stable | https://github.com/DexNom/VIctory |
| BeloBug | AMD | Stable | https://github.com/Belobug/VIctory-Belobug-AMD |
| Kelvaroq | NVIDIA | Unstable | https://github.com/stellarr-studio/kelvaroq |
| Hyphennn | NVIDIA | Unstable | https://github.com/fxceless/victory-fork |
| Uilian | NVIDIA | Unstable | https://github.com/uiliannn/VItoriaBr |
| VIctory | AMD | Unstable | https://github.com/Marvisak/VIctory |
| XCL | AMD + NVIDIA | Unstable | https://github.com/xcl-dev/xcl |
| Iresus | AMD + NVIDIA | Unstable | *(coming soon)* |

The *Stable* / *Unstable* badge is the launcher author's own label, not a statement by the port's author.

> The launcher starts a repository with the first of these scripts it finds: `scripts/play-nvidia.ps1`, `scripts/play.ps1`, `scripts/play-foxhound.ps1`. A repository that has none of them cannot be started from its repository: the launcher says so after downloading it. Use [executable mode](#executable-mode) for it (clear the GitHub field and select the port's exe).

## How a launch works

When you click **Play** the launcher looks at the GitHub field of the selected port.

### Repository mode

Used when the GitHub field holds a link.

```
Play
 │
 ├─ repository not downloaded yet ─────────► download + unpack ─┐
 │                                                              │
 ├─ game exe not selected / missing ─► settings open, nothing starts
 │
 ▼
 ask GitHub for the newest commit of the repository
 │
 ├─ newer than the downloaded copy ─► "Install new version" / "Keep current version"
 │                                         │ install: download again, then continue
 │                                         ▼ keep: continue
 ▼
 SHA-256 of the game exe  ── differs ──► error dialog, nothing starts
 │ matches
 ▼
 powershell -NoProfile -ExecutionPolicy Bypass -File <repo>\scripts\play-….ps1 -Exe <your game exe> <launch arguments>
```

- The repository is unpacked into `repos\<owner>-<repo>\` next to the launcher.
- Your **Launch arguments** are handed to the script as extra parameters (for example `-Safe` or `-RayTracing` for ports whose script knows them). The display mode and resolution of the settings are **not** passed in this mode.
- If GitHub cannot be reached, the update question is skipped and the launch goes on with the copy you have.

### Executable mode

Used when the GitHub field is empty.

The file selected in the settings is started directly, from the **game directory** you chose (or from the exe's own folder), with:

```
-fullscreen | -borderless | -windowed     (the mode of the settings)
-width=<w>  -height=<h>                   (the resolution of the settings)
<your launch arguments>
```

No SHA-256 check is done in this mode, because the file is the port's own program and not the game's executable.

## Game file verification (SHA-256)

In repository mode the file you select is the game's executable. Before **every** launch the launcher computes its SHA-256 (with Windows' `certutil`) and compares it with:

```
e95020b2fa4a721db3df59fdecf75621730ac559d8835252f6c3b658d5a08993
```

- **Match:** the port is started.
- **No match:** the port is **not** started. A dialog says that the file is not the genuine game executable and shows the expected and the found value.
- **The hash cannot be computed** (file locked, `certutil` missing): an error dialog explains why and nothing is started.

The check runs in the background, so the window stays responsive while a large file is read. The status line shows *Verifying the game file…* meanwhile.

To change the expected value, edit the constant `GAME_EXE_SHA256` in `src/main.rs` and rebuild.

## Updates

### Port repositories

"The version of a repository" is the newest **commit of its default branch**. When a port is downloaded, the launcher records that commit in `repos\<owner>-<repo>.sha`.

Before each launch it asks the GitHub API for the newest commit and compares:

- **Same commit:** the launch continues silently.
- **Different commit:** a dialog asks *Install new version* or *Keep current version*. Nothing is replaced without your answer.
  - *Install new version* downloads the repository again, overwrites its files and continues the launch.
  - *Keep current version* continues the launch with what you have. You are asked again at the next launch.
- **No record of the installed version** (for example a folder you put there by hand): no question is asked.
- **GitHub unreachable or rate-limited:** no question is asked.

An update **overwrites files but never deletes anything**. Folders created by the port itself, such as a `target\` build folder, survive, so you do not have to rebuild from zero. Files the repository removed upstream stay on disk.

The **Download** / **Update** button in the settings does the same download on demand, without launching.

### The launcher itself

At startup the launcher asks GitHub for the **latest release** of its own repository and compares the release tag with its version (`1.0.0`). Tags such as `v1.1.0` and `1.1.0` are both understood.

- A newer release opens a small dialog with **Open download page** and **Later**.
- **Settings → About** shows the version and has a **Check for updates** button.

This check is switched off until you tell the launcher where its releases live. In `src/main.rs`:

```rust
const LAUNCHER_VERSION: &str = "1.0.0";
const LAUNCHER_REPO: &str = "https://github.com/<owner>/<repo>";   // empty = no check
```

Keep `version = "1.0.0"` in `Cargo.toml` equal to `LAUNCHER_VERSION`, and tag releases as `v1.0.0`, `v1.1.0`, … (semantic versioning). The launcher never replaces itself: it only opens the release page.

## Settings reference

Open them with the gear button. Changes are kept in memory and written when you leave the launcher; the checkboxes that matter immediately are saved at once.

### «Port» · files

| Field | Meaning |
|---|---|
| Executable | Repository mode: your `game_scarlett_master.exe`. Executable mode: the port's exe |
| Game directory | Working directory for executable mode |
| GitHub repository | `https://github.com/owner/repo`. Empty = executable mode |
| Download / Update | Downloads the repository now. The text next to it shows progress and results |

Paths inside the launcher's folder are stored relative to it, so you can move the whole folder.

### Display

| Setting | Meaning |
|---|---|
| Mode | Fullscreen, Borderless or Windowed (executable mode only) |
| Resolution | Width × height, 640×480 up to 7680×4320 (executable mode only) |

### Launch

| Setting | Meaning |
|---|---|
| Launch arguments | Extra arguments. Executable mode: appended after the display arguments. Repository mode: handed to the port's script |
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
  <owner>-<repo>\           an unpacked port repository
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
| `port_dirs` | string[] | `""` per port | Game directory per port |
| `port_repos` | string[] | see [the ports](#the-ports) | GitHub repository per port |
| `selected_port` | number | `0` | Index of the selected port |
| `mode` | string | `Fullscreen` | `Fullscreen`, `Borderless` or `Windowed` |
| `theme` | string | `System` | `System`, `Light` or `Dark` |
| `width`, `height` | number | `1920`, `1080` | Resolution for executable mode |
| `extra_args` | string | `""` | Launch arguments |
| `close_on_launch` | bool | `false` | Close the launcher after starting the game |
| `show_mascot` | bool | `false` | Show the doodle character |
| `ports_rev` | number | `1` | Layout version of the port list (used for migrations) |

Delete the file to start from scratch.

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
| Change a port's default repository | `default_repos()` |
| Change the expected game hash | `GAME_EXE_SHA256` |
| Set the launcher's own release source | `LAUNCHER_REPO` and `LAUNCHER_VERSION` |
| Change the window corner radius | the `7.0` in `round_window()` |
| Make the character bigger or smaller | `MASCOT_H` |
| Change the banners, logos or font | the files in `src/assets/` |
| Change the news source | `TRACKER_URL` |

## Troubleshooting

**"Wrong game file" / SHA-256 mismatch.**
The selected file is not the build the launcher expects: another version of the game, a modified or damaged file, or the wrong executable. Select `game_scarlett_master.exe` from the intended build, or re-copy it.

**"Select game_scarlett_master.exe".**
Repository mode needs the path of your game's executable in the first field of the settings.

**Download failed.**
Check the connection and the link (`https://github.com/owner/repo`). GitHub's anonymous API allows about 60 requests per hour per IP address; the launcher makes at most two per launch.

**"tar.exe not found" or unpacking failed.**
`tar.exe` ships with Windows 10 build 17063 and later. On older systems, update Windows or unpack the repository's zip into `repos\<owner>-<repo>\` yourself.

**"No play script in the repository".**
The repository has none of the scripts the launcher knows. Start that port in executable mode instead.

**A console window opens and stays busy for minutes.**
It is the port compiling itself the first time. Let it finish.

**The game or the build fails.**
That is the port's business: read its README and its issue tracker. Many ports ask you to attach their log files when you report a problem.

**The window corners look square.**
The launcher rounds them a moment after the window opens. If another program renames the window or the system blocks the call, the corners simply stay square.

**I turned the character off and a title letter was missing.**
It is put back at once. If not, restart the launcher.

## Security and privacy

- The launcher downloads **source code and scripts** from the GitHub repositories you configure and **runs the repository's PowerShell script** with `-ExecutionPolicy Bypass`. Only configure repositories you trust, and read what you download.
- The SHA-256 check protects the *game file*. It does not vouch for the port's code.
- The launcher talks to `github.com`, `api.github.com`, `codeload.github.com` and the community tracker `portwatch-vi.xyz`. It sends no personal data; the only identifying information is the user-agent `IresusLauncher/<version>`.
- It reads your GPU name, video memory and RAM through PowerShell to show them on the home screen. They stay on your PC.

## Known limitations

- Windows only.
- Repository mode starts the repository's own script: the display mode and resolution of the settings are not passed to it.
- The launcher does not install a port's prerequisites (Rust, build tools, DLSS or FSR runtime files, Direct3D 12 runtime). Follow the port's README.
- Updates are compared by commit, not by release, so every commit counts as a new version.
- The launcher's own update is a notification: it opens the release page and does not replace itself.
- The window corners are not anti-aliased.

## Roadmap

- Fill in the **Iresus** port's repository when it is published.
- Add a repository for **AvatarManz**.
- Optionally let the update question remember its answer for a port.
- Walk cycle and poses taken from the character's turnaround sheets (front, three-quarter, side, back, standing and sitting).

## Legal

- No game files, code or assets are included in or downloaded by this launcher. The ports it can start are third-party projects that ask you for your own legally obtained copy of the game. Follow the law of your country and the terms of the game.
- All trademarks belong to their owners.
- Add the licence of your choice here (for example MIT or GPL-3.0). The third-party projects keep their own licences.
