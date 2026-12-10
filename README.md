# Iresus Launcher

**A small, fast desktop launcher for community PC ports of the Xbox Series build of a certain open-world crime game.**
One list for every port, automatic downloads from GitHub, incremental updates, a key-binding editor and a visible shader/pipeline cache, in a single Windows executable.
Written in Rust with [eframe / egui](https://github.com/emilk/egui).

> **Version 1.2.0**
>
> **This project contains no game files, no game code and no game assets.** You need your own legally obtained copy of the game. Iresus Launcher is not affiliated with, endorsed by or sponsored by the game's developer or publisher, by AMD, by NVIDIA, or by any port author.

---

## Table of contents

1. [Features](#features)
2. [Requirements](#requirements)
3. [Quick start](#quick-start)
4. [The ports](#the-ports)
5. [How a launch works](#how-a-launch-works)
6. [Updates](#updates)
7. [Pipeline and shader cache](#pipeline-and-shader-cache)
8. [Keys tab](#keys-tab)
9. [Settings and autosave](#settings-and-autosave)
10. [Files and folders](#files-and-folders)
11. [Configuration file](#configuration-file)
12. [Building from source](#building-from-source)
13. [Troubleshooting](#troubleshooting)
14. [Security and privacy](#security-and-privacy)
15. [Known limitations](#known-limitations)
16. [Legal](#legal)

---

## Features

- **One list for every port.** Name, GPU vendor logo(s), a *Stable* / *Unstable* badge and an *RT* badge (ray tracing) for ports that have it.
- **Downloads ports for you** from their GitHub releases (CNF/larp, larp-amd, Victory Bogdy). The zip is checked against the SHA-256 GitHub lists for it, unpacked next to the launcher, and no `git` or manual unzip is needed.
- **Incremental updates.** An update downloads the release zip, then copies **only the new or changed files**. Identical files are left alone; your own settings and the `data\`, `cache\`, `logs\` and `saves\` folders are never overwritten.
- **Asks before updating.** Before each launch it checks for a newer release and lets you *Install* or *Keep current version*.
- **Keys tab.** Remap the keyboard of each port from the launcher (it edits the port's `controls.ini`).
- **Pipeline cache card.** Shows where the compiled pipeline cache is, how big it is, and lets you open or delete it.
- **Victory Bogdy support.** Start modes, PowerShell 7 check, AMD FSR SDK install, and shader preparation done **once per version and mode**.
- **Everything is saved at once.** Settings are written to disk within half a second of a change.
- **Checks its own version** at every start and shows the result in *Settings → About*.
- English, French and Russian interface, light and dark themes, news and system info on the home screen, optional doodle character.
- Nothing is installed and nothing is written to the registry.

## Requirements

| | |
|---|---|
| OS | Windows 10 (build 17063 or later) or Windows 11, 64-bit |
| Game | Your **own** copy of the game's Xbox Series build, unpacked in a folder that contains `game_scarlett_master.exe` |
| GPU | Direct3D 12 GPU. Victory Bogdy: AMD Radeon only |
| Network | Needed to download ports, to check for updates and to load the news |
| Tools used by the launcher | `tar.exe`, `certutil.exe` and `powershell.exe`, all part of a normal Windows 10/11 |
| Victory Bogdy only | **PowerShell 7** (`winget install --id Microsoft.PowerShell`) and the **BCPack tables file** |

## Quick start

1. Put `iresus-launcher.exe` in a folder of its own, for example `C:\Games\Iresus Launcher\`.
2. Start it and pick a port in the drop-down.
3. Click the **gear** button, and under **files** select your **game folder** (the one with `game_scarlett_master.exe`).
4. *(Victory Bogdy)* In the **setup** card select your BCPack tables file.
5. Click **Play**. If the port is not downloaded yet, the launcher downloads it first and then continues.
6. The first start of a port compiles shaders and pipelines: **wait for it to finish**. See [Pipeline and shader cache](#pipeline-and-shader-cache).

The **Stop** button appears while the game runs and ends its whole process tree.

## The ports

| Port | GPU | Badges | Source |
|---|---|---|---|
| CNF/larp | AMD + NVIDIA | Stable | https://github.com/gamingwithhomie/larp |
| larp-amd | AMD + NVIDIA | Stable | https://github.com/iceboerg00/larp-amd |
| Victory Bogdy | AMD | Stable, RT | https://github.com/ByBogdy/victory-bogdy |
| Iresus | AMD + NVIDIA | Unstable | *(you select its exe)* |

The badges are the launcher author's own labels, not a statement by the port authors. The source of a port can be changed or cleared in its settings.

**CNF/larp and larp-amd** are `larp` builds. CNF/larp publishes one build per GPU vendor; the launcher picks the right one (or the one you force). They are started with `series-x.cmd` or `series-s.cmd` depending on your video memory.

**Victory Bogdy** is an AMD-focused runtime started through PowerShell 7 scripts. Its experimental ray tracing is what the *RT* badge stands for.

## How a launch works

### larp ports (CNF/larp, larp-amd)

1. Checks that the game folder is set.
2. Downloads the port if it is missing.
3. Asks GitHub for the newest release for your GPU; if it differs from the installed one, asks *Install* or *Keep*.
4. Writes `game-dir.txt` and starts `series-x.cmd` / `series-s.cmd` with `LARP_DISPLAY_MODE` and (for sizes larp accepts: 2560×1440, 1920×1080, 1664×936, 1280×720) `LARP_RESOLUTION`.

*GPU build:* **Auto** uses NVIDIA if an NVIDIA GPU is present, else AMD. *Profile:* **Auto** uses Series X from 16 GB of video memory, Series S below. Both can be forced in the settings. The `.cmd` console is hidden: read `repos\<port>\logs\` if something goes wrong.

### Victory Bogdy

1. Checks the game folder, the BCPack tables file and PowerShell 7.
2. Downloads the newest release whose tag looks like `vX.Y.Z` (the repository also hosts `launcher-v…` releases, which are ignored) and picks the `x86-64-v3` zip, which runs on every recent CPU.
3. Asks *Install* or *Keep* if a newer release exists.
4. Once per version, runs `scripts\INSTALL_AMD_FSR.ps1` (the AMD FSR SDK), in a visible console.
5. Starts the script of the selected mode in a **visible console**, with `VICTORY_GAME_DIR` and `VICTORY_BCPACK_TABLES` set:

| Mode | Script |
|---|---|
| Standard | `PLAY_AMD.cmd` |
| Series S + FSR | `PLAY_AMD_FSR.cmd` |
| 1440p | `PLAY_AMD_1440P.cmd` |

The **Launch arguments** field of the settings is passed to that script. The settings also offer **Prepare now** (runs `scripts\PREPARE_AMD.ps1`) and **Install AMD FSR SDK**.

### Executable mode (Iresus)

When the GitHub field of the port is empty, the selected exe is started from its game directory with `-fullscreen | -borderless | -windowed`, `-width=…`, `-height=…` and your launch arguments.

### Repository mode

If you type a GitHub link in the repository field of Iresus, the launcher downloads that repository and runs its `scripts/play-nvidia.ps1`, `play.ps1` or `play-foxhound.ps1`. In this mode the game exe is verified against a built-in SHA-256 (`GAME_EXE_SHA256` in `src/main.rs`) before every launch.

## Updates

### Ports

The "version" of a port is the tag and zip name of its newest suitable release, stored in `repos\<port>.tag`.

- **Same release:** the launch continues silently.
- **Different release:** *Install new version* or *Keep current version*. Nothing is replaced without your answer.
- **GitHub unreachable or rate-limited:** no question is asked.

**What an update does to your files:**

- The zip is downloaded in full (GitHub offers no partial download).
- Each file of the zip is compared with the installed one (size, then content). **Only new or changed files are copied**; the launcher then shows *X files updated · Y unchanged*.
- Never overwritten: `options.ini`, `controls.ini`, `game-dir.txt`, `victory.toml`, and the folders `data\`, `cache\`, `logs\`, `saves\` when they already exist.
- Nothing is ever deleted, so a file removed in a new release stays on disk.

The **Download / Update** button in the settings does the same on demand.

### The launcher itself

At every start (unless switched off in *Settings → About*) the launcher asks GitHub for the newest published release of its own repository and compares it with its version. A newer release opens a dialog with **Open download page** and **Later**; the result is always shown in *About*, together with a **Check for updates** button.

The repository it looks at is editable in *About* (default `https://github.com/impatient13/Iresus-Launcher`; leave the field empty to use the default). Pre-releases and drafts are ignored, and `1.2.0` is newer than `1.2.0-beta.1`.

## Pipeline and shader cache

larp ports keep every compiled pipeline on disk in `repos\<port>\cache\`. Victory Bogdy keeps its cache in `%LOCALAPPDATA%\VIctoryBogdy\cache`. The launcher never touches these folders, not even when it updates a port: after an update the port only compiles what is missing.

The **pipeline cache** card in the settings shows the folder, the number of files and the size, and has **Refresh**, **Open folder** and **Delete cache…** (with a confirmation). Delete it only after a GPU driver change or if the game misbehaves: the next launch then compiles everything again.

Two things the launcher cannot change:

- At each start, the game re-creates in memory the pipelines it already compiled, reading them from the cache. That counter at the top of the game window is done by the port itself.
- Whether a port's cache is reused after one of its updates is decided by the port.

For Victory Bogdy the launcher records which "version|mode" pairs already went through the first preparation (`repos\victory-bogdy.prepared`) and shows it in the settings.

## Keys tab

*Settings → Keys* edits the `controls.ini` of the selected port: `repos\<port>\controls.ini` for the larp ports, `repos\victory-bogdy\controls.ini` for Victory Bogdy.

- Click an action, then press the new key (or mouse button 3/4/5; modifier keys work too).
- **+** adds a second key, **×** restores the default, **…** lists keys that cannot be captured (CapsLock, left/right Shift/Ctrl/Alt, numpad digits, *None* to unbind).
- Also: mouse sensitivity, inverted look, inverted wheel, vehicle camera auto-center and keyboard driving (*Port default / On / Off*).
- **Reset all keys** and **Open folder** are at the bottom.

Changes are written at once. Comments and unknown lines of the file are kept, and an update never overwrites it. Restart the game to apply them. Some actions only exist in recent larp builds and are hidden for larp-amd. Ports without such a file (Iresus) show a note instead.

> The Victory Bogdy `controls.ini` location and format are assumed to match larp's; they are not documented in the sources this launcher was written against.

## Settings and autosave

Every setting is written to `launcher_config.json` within half a second of a change, and again when the launcher closes. The write is atomic (temporary file, then rename). An unreadable file is kept as `launcher_config.json.bak` instead of being overwritten.

Settings tabs: **General** (files, build, Victory setup, pipeline cache, display, launch, appearance, about) and **Keys**. The last tab you used is remembered.

## Files and folders

Next to the executable:

```
iresus-launcher.exe
launcher_config.json        settings (written as soon as they change)
repos\
  larp-nvidia\              CNF/larp, NVIDIA build
    bin\larp.exe  series-x.cmd  series-s.cmd
    options.ini  controls.ini  game-dir.txt
    cache\  data\  logs\    pipeline cache, saves, logs (created by the game)
  larp-nvidia.tag           release tag | zip name
  larp-amd\  larp-amd.tag   CNF/larp, AMD build
  iceboerg-nvidia\ iceboerg-amd\ (+ .tag)   larp-amd port
  victory-bogdy\            Victory Bogdy (unpacked release zip)
    victory-amd.exe  scripts\  PLAY_AMD*.cmd
  victory-bogdy.tag         release tag | zip name
  victory-bogdy.prepared    "version|mode" pairs already prepared
  victory-bogdy.fsr         versions whose AMD FSR SDK install ran
  <owner>-<repo>\ (+ .sha)  repository mode only
```

## Configuration file

`launcher_config.json` is plain JSON. Missing fields fall back to their defaults, so old files keep working. The port list changed in this version (Victory Bogdy was inserted before Iresus); old files are migrated automatically.

| Field | Type | Default | Meaning |
|---|---|---|---|
| `game_exe` | string | `""` | Legacy field, ignored |
| `port_exes` | string[] | `""` per port | Executable per port, parallel to the port list |
| `port_dirs` | string[] | `""` per port | Game folder per port |
| `port_repos` | string[] | see [the ports](#the-ports) | GitHub repository per port |
| `selected_port` | number | `0` | Selected port |
| `mode` | string | `Fullscreen` | Fullscreen, Borderless or Windowed |
| `width`, `height` | number | `1920`, `1080` | Resolution |
| `extra_args` | string | `""` | Launch arguments (executable mode and Victory Bogdy) |
| `close_on_launch` | bool | `false` | Close the launcher when the game starts |
| `show_mascot` | bool | `false` | Show the doodle character |
| `theme`, `lang` | string | system, `En` | Appearance and language |
| `cnf_vendor` | number | `0` | larp GPU build: 0 auto, 1 NVIDIA, 2 AMD |
| `cnf_console` | number | `0` | larp profile: 0 auto, 1 Series X, 2 Series S |
| `victory_mode` | number | `0` | Victory Bogdy: 0 standard, 1 Series S + FSR, 2 1440p |
| `victory_tables` | string | `""` | Path of the BCPack tables file |
| `check_updates` | bool | `true` | Check for a new launcher version at every start |
| `launcher_repo` | string | `""` | GitHub repository for launcher updates (empty = default) |
| `settings_tab` | number | `0` | Last settings tab: 0 general, 1 keys |
| `ports_rev` | number | `4` | Internal: port list revision, do not edit |

## Building from source

```
cargo build --release
cargo test
```

The executable is `target\release\iresus-launcher.exe`. All assets are compiled into it with `include_bytes!`. The launcher version comes from `Cargo.toml`.

`cargo test` covers version comparison, the `controls.ini` merge (comments kept, aliases removed), key naming and the port list.

**Adding a port:** add a `PortEntry` in `default_ports()` (and its repository in `default_repos()`), then bump `PORTS_REV` and add a migration step in `load_config()` that inserts the new slot into `port_exes`, `port_dirs` and `port_repos`.

## Troubleshooting

| Problem | What to do |
|---|---|
| "Select your game folder" | The folder must contain `game_scarlett_master.exe` |
| "PowerShell 7 not found" | `winget install --id Microsoft.PowerShell`, then restart the launcher |
| Victory: "Select your BCPack tables file" | Set it in the Victory Bogdy setup card |
| Victory: AMD SDK missing | Press **Install AMD FSR SDK** in the setup card |
| First start takes very long | Shaders and pipelines compile once; wait for it to finish |
| Game misbehaves after a GPU driver update | Delete the pipeline cache from the settings |
| A key change has no effect | Restart the game; check the path shown in the Keys tab |
| Update check says "Repository not found" | Fix the update source in *Settings → About* |
| Settings look reset | Look for `launcher_config.json.bak` next to the exe, and make sure the exe is in the same folder as before |
| A download is reported corrupted | Retry; the zip did not match its SHA-256 |

Before testing an unstable or experimental port, keep a copy of its `data\` folder.

## Security and privacy

- The launcher talks only to GitHub (releases and the repositories you configure) and to the community news tracker.
- Downloaded zips are verified against the SHA-256 GitHub lists for them when it is provided.
- Scripts are started with `-ExecutionPolicy Bypass` from the unpacked release; only configure sources you trust.
- Settings stay in a local JSON file. No telemetry, nothing sent about you.

## Known limitations

- Windows only.
- Updates download the full zip; only the copy is incremental.
- Files removed in a new release are not deleted.
- The Victory Bogdy integration follows the project's public documentation; scripts of a future release may need adjustments.
- The launcher cannot skip the game's own start-up loading of compiled pipelines.

## Legal

No game content is distributed with, or downloaded by, this launcher beyond the community ports you configure. You are responsible for owning a legitimate copy of the game and for respecting the licences of each port. The software is provided as is, without warranty.
