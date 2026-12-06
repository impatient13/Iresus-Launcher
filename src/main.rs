#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui::text::{LayoutJob, TextFormat};
use eframe::egui::{
    self, vec2, Align, Align2, Color32, ColorImage, FontId, Layout, Painter, Pos2, Rect, RichText,
    Rounding, Shape, Stroke, TextureHandle, TextureOptions, UiBuilder,
};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Clone, Copy)]
#[allow(dead_code)]
struct Palette {
    side: Color32,
    side_soft: Color32,
    side_text: Color32,
    side_title: Color32,
    bg: Color32,
    card: Color32,
    field: Color32,
    text: Color32,
    muted: Color32,
    line: Color32,
    edge: Color32,
    select_fill: Color32,
    select_text: Color32,
    accent: Color32,
    accent_edge: Color32,
    outline: Color32,
    accent_hover: Color32,
    on_accent: Color32,
    mint: Color32,
    coral: Color32,
}

const AMBER: Color32 = Color32::from_rgb(190, 190, 190);

fn palette(dark: bool) -> Palette {
    if dark {
        Palette {
            side: Color32::from_rgb(8, 8, 8),
            side_soft: Color32::from_rgb(18, 18, 18),
            side_text: Color32::from_rgb(150, 150, 150),
            side_title: Color32::from_rgb(245, 245, 245),
            bg: Color32::from_rgb(12, 12, 12),
            card: Color32::from_rgb(20, 20, 20),
            field: Color32::from_rgb(10, 10, 10),
            text: Color32::from_rgb(235, 235, 235),
            muted: Color32::from_rgb(140, 140, 140),
            line: Color32::from_rgb(40, 40, 40),
            edge: Color32::from_rgb(230, 230, 230),
            select_fill: Color32::from_rgb(240, 240, 240),
            select_text: Color32::from_rgb(0, 0, 0),
            accent: Color32::from_rgb(245, 245, 245),
            accent_edge: Color32::from_rgb(255, 255, 255),
            outline: Color32::from_rgb(70, 70, 70),
            accent_hover: Color32::from_rgb(255, 255, 255),
            on_accent: Color32::from_rgb(0, 0, 0),
            mint: Color32::from_rgb(235, 235, 235),
            coral: Color32::from_rgb(150, 150, 150),
        }
    } else {
        Palette {
            side: Color32::from_rgb(255, 255, 255),
            side_soft: Color32::from_rgb(240, 240, 240),
            side_text: Color32::from_rgb(100, 100, 100),
            side_title: Color32::from_rgb(10, 10, 10),
            bg: Color32::from_rgb(245, 245, 245),
            card: Color32::from_rgb(255, 255, 255),
            field: Color32::from_rgb(240, 240, 240),
            text: Color32::from_rgb(15, 15, 15),
            muted: Color32::from_rgb(110, 110, 110),
            line: Color32::from_rgb(220, 220, 220),
            edge: Color32::from_rgb(20, 20, 20),
            select_fill: Color32::from_rgb(15, 15, 15),
            select_text: Color32::from_rgb(255, 255, 255),
            accent: Color32::from_rgb(15, 15, 15),
            accent_edge: Color32::from_rgb(15, 15, 15),
            outline: Color32::from_rgb(190, 190, 190),
            accent_hover: Color32::from_rgb(60, 60, 60),
            on_accent: Color32::from_rgb(255, 255, 255),
            mint: Color32::from_rgb(30, 30, 30),
            coral: Color32::from_rgb(120, 120, 120),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Default)]
enum Mode {
    #[default]
    Fullscreen,
    Borderless,
    Windowed,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Default)]
enum ThemeChoice {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Clone, Copy, PartialEq)]
enum Vendor {
    Amd,
    Nvidia,
}

#[derive(Clone)]
struct PortEntry {
    name: String,
    vendors: &'static [Vendor],
    stable: bool,
    cnf: bool,
}

impl PortEntry {
    fn new(name: &str, vendors: &'static [Vendor], stable: bool, cnf: bool) -> Self {
        Self { name: name.to_string(), vendors, stable, cnf }
    }
}

const CNF_REPO: &str = "https://github.com/gamingwithhomie/larp";

fn default_ports() -> Vec<PortEntry> {
    use Vendor::{Amd, Nvidia};
    vec![
        PortEntry::new("CNF/larp", &[Amd, Nvidia], true, true),
        PortEntry::new("Iresus", &[Amd, Nvidia], false, false),
    ]
}

fn default_repos() -> Vec<String> {
    default_ports()
        .iter()
        .map(|p| if p.cnf { CNF_REPO.to_string() } else { String::new() })
        .collect()
}

const AMD_PNG: &[u8] = include_bytes!("assets/amd_logo.png");
const NVIDIA_PNG: &[u8] = include_bytes!("assets/nvidia_logo.png");

fn prepare_icon(bytes: &[u8]) -> Option<ColorImage> {
    use image::imageops::{self, FilterType};
    let mut img = image::load_from_memory(bytes).ok()?.into_rgba8();
    let (w, h) = img.dimensions();
    if w == 0 || h == 0 {
        return None;
    }
    let is_bg = |p: &image::Rgba<u8>| p.0[3] < 10 || (p.0[0] > 235 && p.0[1] > 235 && p.0[2] > 235);

    let mut bg = vec![false; (w * h) as usize];
    let mut stack: Vec<(u32, u32)> = Vec::new();
    for x in 0..w {
        stack.push((x, 0));
        stack.push((x, h - 1));
    }
    for y in 0..h {
        stack.push((0, y));
        stack.push((w - 1, y));
    }
    while let Some((x, y)) = stack.pop() {
        let i = (y * w + x) as usize;
        if bg[i] || !is_bg(img.get_pixel(x, y)) {
            continue;
        }
        bg[i] = true;
        if x > 0 { stack.push((x - 1, y)); }
        if x + 1 < w { stack.push((x + 1, y)); }
        if y > 0 { stack.push((x, y - 1)); }
        if y + 1 < h { stack.push((x, y + 1)); }
    }

    let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0u32, 0u32);
    for y in 0..h {
        for x in 0..w {
            if bg[(y * w + x) as usize] {
                img.put_pixel(x, y, image::Rgba([0, 0, 0, 0]));
            } else {
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x);
                y1 = y1.max(y);
            }
        }
    }
    if x1 < x0 || y1 < y0 {
        return None;
    }
    let cropped = imageops::crop_imm(&img, x0, y0, x1 - x0 + 1, y1 - y0 + 1).to_image();
    let small = imageops::resize(&cropped, 64, 64, FilterType::Lanczos3);
    Some(ColorImage::from_rgba_unmultiplied([64, 64], small.as_raw()))
}

struct Icons {
    amd: Option<TextureHandle>,
    nvidia: Option<TextureHandle>,
}

impl Icons {
    fn load(ctx: &egui::Context) -> Self {
        let tex = |name: &str, bytes: &[u8]| {
            prepare_icon(bytes).map(|img| ctx.load_texture(name, img, TextureOptions::LINEAR))
        };
        Self { amd: tex("amd_logo", AMD_PNG), nvidia: tex("nvidia_logo", NVIDIA_PNG) }
    }

    fn get(&self, v: Vendor) -> Option<&TextureHandle> {
        match v {
            Vendor::Amd => self.amd.as_ref(),
            Vendor::Nvidia => self.nvidia.as_ref(),
        }
    }
}

fn path_row(ui: &mut egui::Ui, p: &Palette, full_w: f32, field: &mut String, hint: &str) -> bool {
    const BTN_W: f32 = 84.0;
    const H: f32 = 28.0;
    let mut clicked = false;
    ui.allocate_ui_with_layout(vec2(full_w, H), Layout::left_to_right(Align::Center), |ui| {
        let gap = ui.spacing().item_spacing.x;
        ui.add_sized(
            vec2(full_w - BTN_W - gap, H),
            egui::TextEdit::singleline(field)
                .font(egui::TextStyle::Monospace)
                .hint_text(hint)
                .vertical_align(Align::Center),
        );
        clicked = ui
            .add_sized(
                vec2(BTN_W, H),
                egui::Button::new("Browse").stroke(Stroke::new(1.0_f32, p.outline)),
            )
            .clicked();
    });
    clicked
}

fn port_row(ui: &mut egui::Ui, p: &Palette, icons: &Icons, entry: &PortEntry, selected: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter().clone();
        if selected {
            painter.rect_filled(rect, Rounding::same(7.0), p.select_fill);
        } else if resp.hovered() {
            painter.rect_filled(rect, Rounding::same(7.0), p.line);
        }
        let text_color = if selected { p.select_text } else { p.text };
        let cy = rect.center().y;
        let x = draw_vendor_icons(&painter, icons, entry.vendors, rect.left() + 8.0, cy, 2);
        painter.text(
            Pos2::new(x + 4.0, cy),
            Align2::LEFT_CENTER,
            &entry.name,
            FontId::proportional(14.0),
            text_color,
        );
        let under = if selected { p.select_fill } else { p.field };
        draw_badge(&painter, p, rect.right() - 8.0, cy, entry.stable, under);
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
struct Config {
    game_exe: String,
    port_exes: Vec<String>,
    port_dirs: Vec<String>,
    selected_port: usize,
    mode: Mode,
    theme: ThemeChoice,
    width: u32,
    height: u32,
    extra_args: String,
    close_on_launch: bool,
    show_mascot: bool,
    port_repos: Vec<String>,
    #[serde(default = "ports_rev_zero")]
    ports_rev: u32,
    /// 0 = auto-detect, 1 = NVIDIA, 2 = AMD (which CNF/larp build to download)
    cnf_vendor: u8,
    /// 0 = auto (by VRAM), 1 = Series X, 2 = Series S
    cnf_console: u8,
}

const PORTS_REV: u32 = 2;

fn ports_rev_zero() -> u32 {
    0
}

impl Default for Config {
    fn default() -> Self {
        Self {
            game_exe: String::new(),
            port_exes: vec![String::new(); default_ports().len()],
            port_dirs: vec![String::new(); default_ports().len()],
            selected_port: 0,
            mode: Mode::Fullscreen,
            theme: ThemeChoice::System,
            width: 1920,
            height: 1080,
            extra_args: String::new(),
            close_on_launch: false,
            show_mascot: false,
            port_repos: default_repos(),
            ports_rev: PORTS_REV,
            cnf_vendor: 0,
            cnf_console: 0,
        }
    }
}

fn base_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
}

fn config_path() -> PathBuf {
    base_dir().join("launcher_config.json")
}

fn load_config() -> Config {
    let mut cfg: Config = std::fs::read_to_string(config_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    if cfg.ports_rev < 1 {
        if !cfg.port_exes.is_empty() {
            cfg.port_exes.insert(0, String::new());
        }
        if !cfg.port_dirs.is_empty() {
            cfg.port_dirs.insert(0, String::new());
        }
        cfg.selected_port += 1;
        cfg.ports_rev = 1;
    }
    if cfg.ports_rev < 2 {
        // Old list had 10 ports and Iresus was the last one (index 9).
        // New list: 0 = CNF/larp, 1 = Iresus.
        cfg.port_exes.resize(10, String::new());
        cfg.port_dirs.resize(10, String::new());
        let iresus_exe = cfg.port_exes[9].clone();
        let iresus_dir = cfg.port_dirs[9].clone();
        // CNF/larp starts from the game exe of the old selection if there was one.
        let old_sel = cfg.selected_port.min(9);
        // (not from Iresus: its exe is the port itself, not the game).
        let cnf_exe = if old_sel == 9 { String::new() } else { cfg.port_exes[old_sel].clone() };
        cfg.port_exes = vec![cnf_exe, iresus_exe];
        cfg.port_dirs = vec![String::new(), iresus_dir];
        cfg.port_repos = default_repos();
        cfg.selected_port = if old_sel == 9 { 1 } else { 0 };
        cfg.ports_rev = PORTS_REV;
    }
    let n = default_ports().len();
    if cfg.port_exes.len() < n {
        cfg.port_exes.resize(n, String::new());
    }
    if cfg.port_dirs.len() < n {
        cfg.port_dirs.resize(n, String::new());
    }
    if cfg.port_repos.len() < n {
        let defaults = default_repos();
        for i in cfg.port_repos.len()..n {
            cfg.port_repos.push(defaults.get(i).cloned().unwrap_or_default());
        }
    }
    // CNF/larp is configured with the game FOLDER (port_dirs[0]); keep an old exe choice.
    if cfg.port_dirs[0].trim().is_empty() && !cfg.port_exes[0].trim().is_empty() {
        if let Some(parent) = Path::new(&cfg.port_exes[0]).parent() {
            cfg.port_dirs[0] = parent.to_string_lossy().to_string();
        }
    }
    cfg.selected_port = cfg.selected_port.min(n.saturating_sub(1));
    cfg
}

fn save_config(cfg: &Config) {
    if let Ok(s) = serde_json::to_string_pretty(cfg) {
        let _ = std::fs::write(config_path(), s);
    }
}

fn resolve_path(raw: &str) -> PathBuf {
    let p = PathBuf::from(raw);
    if p.is_absolute() { p } else { base_dir().join(p) }
}

fn make_relative(p: PathBuf) -> String {
    p.strip_prefix(base_dir())
        .map(|r| r.to_string_lossy().to_string())
        .unwrap_or_else(|_| p.to_string_lossy().to_string())
}

#[cfg(windows)]
mod winround {
    use std::ffi::c_void;

    #[repr(C)]
    #[derive(Default)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }

    #[link(name = "user32")]
    extern "system" {
        fn FindWindowW(class_name: *const u16, window_name: *const u16) -> *mut c_void;
        fn GetWindowRect(hwnd: *mut c_void, rect: *mut Rect) -> i32;
        fn SetWindowRgn(hwnd: *mut c_void, rgn: *mut c_void, redraw: i32) -> i32;
    }
    #[link(name = "gdi32")]
    extern "system" {
        fn CreateRoundRectRgn(l: i32, t: i32, r: i32, b: i32, w: i32, h: i32) -> *mut c_void;
    }

    pub fn apply(title: &str, logical_w: f32, radius: f32) -> bool {
        let wide: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe {
            let hwnd = FindWindowW(std::ptr::null(), wide.as_ptr());
            if hwnd.is_null() {
                return false;
            }
            let mut r = Rect::default();
            if GetWindowRect(hwnd, &mut r) == 0 {
                return false;
            }
            let (w, h) = (r.right - r.left, r.bottom - r.top);
            if w <= 0 || h <= 0 {
                return false;
            }
            let scale = w as f32 / logical_w;
            let d = (radius * 2.0 * scale).round() as i32;
            let rgn = CreateRoundRectRgn(0, 0, w + 1, h + 1, d, d);
            if rgn.is_null() {
                return false;
            }
            SetWindowRgn(hwnd, rgn, 1) != 0
        }
    }
}

fn round_window() -> bool {
    #[cfg(windows)]
    {
        winround::apply("Iresus Launcher", WIN_W, 7.0)
    }
    #[cfg(not(windows))]
    {
        true
    }
}

fn http_agent(secs: u64) -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(secs))
        .user_agent(concat!("IresusLauncher/", env!("CARGO_PKG_VERSION")))
        .build()
}

fn parse_version(v: &str) -> Vec<u32> {
    v.trim()
        .trim_start_matches(|c: char| c == 'v' || c == 'V')
        .split(|c: char| !c.is_ascii_digit())
        .filter(|p| !p.is_empty())
        .map(|p| p.parse().unwrap_or(0))
        .collect()
}

fn is_newer(a: &str, b: &str) -> bool {
    let (mut x, mut y) = (parse_version(a), parse_version(b));
    let n = x.len().max(y.len());
    x.resize(n, 0);
    y.resize(n, 0);
    x > y
}

fn fetch_latest_release(repo_url: &str) -> Option<(String, String)> {
    let (o, r) = parse_github(repo_url)?;
    let body = http_agent(8)
        .get(&format!("https://api.github.com/repos/{o}/{r}/releases/latest"))
        .set("Accept", "application/vnd.github+json")
        .call()
        .ok()?
        .into_string()
        .ok()?;
    let v: serde_json::Value = serde_json::from_str(&body).ok()?;
    let tag = v["tag_name"].as_str()?.to_string();
    let url = v["html_url"]
        .as_str()
        .map(|s| s.to_string())
        .unwrap_or_else(|| format!("https://github.com/{o}/{r}/releases/latest"));
    Some((tag, url))
}

fn fetch_remote_sha(repo_url: &str) -> Option<String> {
    let (o, r) = parse_github(repo_url)?;
    let body = http_agent(8)
        .get(&format!("https://api.github.com/repos/{o}/{r}/commits/HEAD"))
        .set("Accept", "application/vnd.github+json")
        .call()
        .ok()?
        .into_string()
        .ok()?;
    let v: serde_json::Value = serde_json::from_str(&body).ok()?;
    v["sha"].as_str().map(|s| s.to_string())
}

fn installed_sha_path(repo_url: &str) -> Option<PathBuf> {
    parse_github(repo_url).map(|(o, r)| repos_dir().join(format!("{o}-{r}.sha")))
}

fn read_installed_sha(repo_url: &str) -> Option<String> {
    let t = std::fs::read_to_string(installed_sha_path(repo_url)?).ok()?;
    let t = t.trim().to_string();
    if t.is_empty() { None } else { Some(t) }
}

fn sha256_file(path: &Path) -> Result<String, String> {
    let mut cmd = Command::new("certutil");
    cmd.arg("-hashfile").arg(path).arg("SHA256");
    hide_window(&mut cmd);
    let out = cmd.output().map_err(|e| format!("certutil is not available: {e}"))?;
    if !out.status.success() {
        return Err("certutil could not read the file".to_string());
    }
    for line in String::from_utf8_lossy(&out.stdout).lines() {
        let h: String = line.chars().filter(|c| !c.is_whitespace()).collect();
        if h.len() == 64 && h.chars().all(|c| c.is_ascii_hexdigit()) {
            return Ok(h.to_lowercase());
        }
    }
    Err("Could not read the SHA-256 of the file".to_string())
}

enum RepoMsg {
    Progress(String),
    Done(Result<PathBuf, String>),
}

fn parse_github(url: &str) -> Option<(String, String)> {
    let u = url.trim().trim_end_matches('/');
    let u = u.strip_prefix("https://").or_else(|| u.strip_prefix("http://")).unwrap_or(u);
    let u = u.strip_prefix("www.").unwrap_or(u);
    let rest = u.strip_prefix("github.com/")?;
    let mut it = rest.split('/');
    let owner = it.next()?.trim();
    let repo = it.next()?.trim().trim_end_matches(".git");
    if owner.is_empty() || repo.is_empty() {
        return None;
    }
    Some((owner.to_string(), repo.to_string()))
}

fn repos_dir() -> PathBuf {
    base_dir().join("repos")
}

fn repo_root(url: &str) -> Option<PathBuf> {
    parse_github(url).map(|(o, r)| repos_dir().join(format!("{o}-{r}")))
}

fn repo_script(root: &Path) -> Option<PathBuf> {
    ["scripts/play-nvidia.ps1", "scripts/play.ps1", "scripts/play-foxhound.ps1"]
        .iter()
        .map(|s| root.join(s))
        .find(|p| p.is_file())
}

fn hide_window(cmd: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    #[cfg(not(windows))]
    {
        let _ = cmd;
    }
}

fn copy_tree(src: &Path, dst: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dst)?;
    for e in std::fs::read_dir(src)? {
        let e = e?;
        let to = dst.join(e.file_name());
        if e.file_type()?.is_dir() {
            copy_tree(&e.path(), &to)?;
        } else {
            std::fs::copy(e.path(), &to)?;
        }
    }
    Ok(())
}

fn download_repo(url: &str, tx: &Sender<RepoMsg>) -> Result<PathBuf, String> {
    let (owner, repo) = parse_github(url).ok_or_else(|| "Not a GitHub link".to_string())?;
    let work = repos_dir();
    std::fs::create_dir_all(&work).map_err(|e| format!("Cannot create repos folder: {e}"))?;
    let root = work.join(format!("{owner}-{repo}"));
    let zip = work.join(format!("{owner}-{repo}.zip"));
    let tmp = work.join(format!("{owner}-{repo}.tmp"));
    let _ = std::fs::remove_dir_all(&tmp);
    let remote_sha = fetch_remote_sha(url);

    let _ = tx.send(RepoMsg::Progress("Downloading…".into()));
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(15))
        .timeout_read(Duration::from_secs(60))
        .user_agent(concat!("IresusLauncher/", env!("CARGO_PKG_VERSION")))
        .build();
    let resp = agent
        .get(&format!("https://github.com/{owner}/{repo}/archive/HEAD.zip"))
        .call()
        .map_err(|e| format!("Download failed: {e}"))?;
    let total: u64 = resp.header("Content-Length").and_then(|v| v.parse().ok()).unwrap_or(0);
    let mut reader = resp.into_reader();
    let mut file = std::fs::File::create(&zip).map_err(|e| format!("Cannot write the zip: {e}"))?;
    let mut buf = vec![0u8; 64 * 1024];
    let mut got = 0u64;
    let mut last = Instant::now();
    loop {
        let n = reader.read(&mut buf).map_err(|e| format!("Download failed: {e}"))?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n]).map_err(|e| format!("Cannot write the zip: {e}"))?;
        got += n as u64;
        if last.elapsed() > Duration::from_millis(250) {
            last = Instant::now();
            let msg = if total > 0 {
                format!("Downloading… {} %", got * 100 / total)
            } else {
                format!("Downloading… {:.1} MB", got as f64 / 1_048_576.0)
            };
            let _ = tx.send(RepoMsg::Progress(msg));
        }
    }
    drop(file);

    let _ = tx.send(RepoMsg::Progress("Unpacking…".into()));
    std::fs::create_dir_all(&tmp).map_err(|e| format!("Cannot unpack: {e}"))?;
    let mut cmd = Command::new("tar");
    cmd.arg("-xf").arg(&zip).arg("-C").arg(&tmp);
    hide_window(&mut cmd);
    let out = cmd.output().map_err(|e| format!("tar.exe not found: {e}"))?;
    if !out.status.success() {
        return Err(format!("Unpacking failed: {}", String::from_utf8_lossy(&out.stderr).trim()));
    }
    let inner = std::fs::read_dir(&tmp)
        .map_err(|e| e.to_string())?
        .filter_map(|e| e.ok())
        .find(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
        .map(|e| e.path())
        .unwrap_or_else(|| tmp.clone());
    copy_tree(&inner, &root).map_err(|e| format!("Cannot copy the files: {e}"))?;
    let _ = std::fs::remove_dir_all(&tmp);
    let _ = std::fs::remove_file(&zip);
    if let Some(sha) = remote_sha {
        let _ = std::fs::write(work.join(format!("{owner}-{repo}.sha")), sha);
    }
    Ok(root)
}

// ───────────────────────── CNF/larp (GitHub releases) ─────────────────────────

fn cnf_dir_name(v: Vendor) -> &'static str {
    match v {
        Vendor::Nvidia => "larp-nvidia",
        Vendor::Amd => "larp-amd",
    }
}

fn cnf_root(v: Vendor) -> PathBuf {
    repos_dir().join(cnf_dir_name(v))
}

fn cnf_installed(v: Vendor) -> bool {
    cnf_root(v).join("bin").join("larp.exe").is_file()
}

fn cnf_tag_path(v: Vendor) -> PathBuf {
    repos_dir().join(format!("{}.tag", cnf_dir_name(v)))
}

fn read_cnf_tag(v: Vendor) -> Option<String> {
    let t = std::fs::read_to_string(cnf_tag_path(v)).ok()?;
    let t = t.trim().to_string();
    if t.is_empty() { None } else { Some(t) }
}

fn gpu_is(name: &str, v: Vendor) -> bool {
    let n = name.to_ascii_lowercase();
    match v {
        Vendor::Nvidia => ["nvidia", "geforce", "rtx", "gtx"].iter().any(|k| n.contains(k)),
        Vendor::Amd => ["amd", "radeon"].iter().any(|k| n.contains(k)),
    }
}

struct CnfAsset {
    tag: String,
    name: String,
    url: String,
    size: u64,
    sha256: Option<String>,
}

/// Newest release that carries a Windows FULL zip for this GPU vendor.
/// (NVIDIA lives in the "Stable" release, AMD in the "AMD Radeon [Test]" pre-release,
/// so `/releases/latest` is not enough: the whole list is scanned, newest first.)
fn find_cnf_asset(repo_url: &str, v: Vendor) -> Result<CnfAsset, String> {
    let (o, r) = parse_github(repo_url).ok_or_else(|| "Not a GitHub link".to_string())?;
    let body = http_agent(20)
        .get(&format!("https://api.github.com/repos/{o}/{r}/releases?per_page=30"))
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("Cannot reach GitHub: {e}"))?
        .into_string()
        .map_err(|e| format!("Cannot read the GitHub answer: {e}"))?;
    let list: serde_json::Value =
        serde_json::from_str(&body).map_err(|e| format!("Bad answer from GitHub: {e}"))?;
    let want = match v {
        Vendor::Nvidia => "nvidia",
        Vendor::Amd => "amd",
    };
    let arr = list.as_array().ok_or_else(|| "Bad answer from GitHub".to_string())?;
    for rel in arr {
        if rel["draft"].as_bool().unwrap_or(false) {
            continue;
        }
        let tag = rel["tag_name"].as_str().unwrap_or("").to_string();
        let Some(assets) = rel["assets"].as_array() else { continue };
        for a in assets {
            let name = a["name"].as_str().unwrap_or("");
            let l = name.to_ascii_lowercase();
            if l.ends_with(".zip")
                && l.contains("windows")
                && l.contains(want)
                && l.contains("full")
            {
                let Some(url) = a["browser_download_url"].as_str() else { continue };
                return Ok(CnfAsset {
                    tag,
                    name: name.to_string(),
                    url: url.to_string(),
                    size: a["size"].as_u64().unwrap_or(0),
                    sha256: a["digest"]
                        .as_str()
                        .and_then(|d| d.strip_prefix("sha256:"))
                        .map(|d| d.to_lowercase()),
                });
            }
        }
    }
    Err(format!("No Windows {} FULL zip found in the releases of {o}/{r}", want.to_uppercase()))
}

fn fetch_cnf_latest(repo_url: &str, v: Vendor) -> Option<String> {
    find_cnf_asset(repo_url, v).ok().map(|a| format!("{}|{}", a.tag, a.name))
}

fn find_larp_root(dir: &Path, depth: u32) -> Option<PathBuf> {
    if dir.join("bin").join("larp.exe").is_file() {
        return Some(dir.to_path_buf());
    }
    if depth == 0 {
        return None;
    }
    for e in std::fs::read_dir(dir).ok()?.filter_map(|e| e.ok()) {
        if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
            if let Some(found) = find_larp_root(&e.path(), depth - 1) {
                return Some(found);
            }
        }
    }
    None
}

/// Like `copy_tree`, but never overwrites the user's own settings on an update.
fn copy_tree_keep(src: &Path, dst: &Path) -> std::io::Result<()> {
    const KEEP: [&str; 3] = ["options.ini", "controls.ini", "game-dir.txt"];
    std::fs::create_dir_all(dst)?;
    for e in std::fs::read_dir(src)? {
        let e = e?;
        let to = dst.join(e.file_name());
        if e.file_type()?.is_dir() {
            copy_tree_keep(&e.path(), &to)?;
        } else {
            let name = e.file_name().to_string_lossy().to_ascii_lowercase();
            if KEEP.contains(&name.as_str()) && to.exists() {
                continue;
            }
            std::fs::copy(e.path(), &to)?;
        }
    }
    Ok(())
}

fn download_cnf(url: &str, v: Vendor, tx: &Sender<RepoMsg>) -> Result<PathBuf, String> {
    let _ = tx.send(RepoMsg::Progress("Looking for the latest release…".into()));
    let asset = find_cnf_asset(url, v)?;

    let work = repos_dir();
    std::fs::create_dir_all(&work).map_err(|e| format!("Cannot create repos folder: {e}"))?;
    let root = cnf_root(v);
    let zip = work.join(format!("{}.zip", cnf_dir_name(v)));
    let tmp = work.join(format!("{}.tmp", cnf_dir_name(v)));
    let _ = std::fs::remove_dir_all(&tmp);

    let _ = tx.send(RepoMsg::Progress(format!("Downloading {}…", asset.tag)));
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(15))
        .timeout_read(Duration::from_secs(60))
        .user_agent(concat!("IresusLauncher/", env!("CARGO_PKG_VERSION")))
        .build();
    let resp = agent
        .get(&asset.url)
        .call()
        .map_err(|e| format!("Download failed: {e}"))?;
    let total: u64 = resp
        .header("Content-Length")
        .and_then(|h| h.parse().ok())
        .filter(|n| *n > 0)
        .unwrap_or(asset.size);
    let mut reader = resp.into_reader();
    let mut file = std::fs::File::create(&zip).map_err(|e| format!("Cannot write the zip: {e}"))?;
    let mut buf = vec![0u8; 64 * 1024];
    let mut got = 0u64;
    let mut last = Instant::now();
    loop {
        let n = reader.read(&mut buf).map_err(|e| format!("Download failed: {e}"))?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n]).map_err(|e| format!("Cannot write the zip: {e}"))?;
        got += n as u64;
        if last.elapsed() > Duration::from_millis(250) {
            last = Instant::now();
            let msg = if total > 0 {
                format!("Downloading {}… {} %", asset.tag, (got * 100 / total).min(100))
            } else {
                format!("Downloading {}… {:.1} MB", asset.tag, got as f64 / 1_048_576.0)
            };
            let _ = tx.send(RepoMsg::Progress(msg));
        }
    }
    drop(file);

    if let Some(expected) = &asset.sha256 {
        let _ = tx.send(RepoMsg::Progress("Verifying the download…".into()));
        let got_hash = sha256_file(&zip)?;
        if !got_hash.eq_ignore_ascii_case(expected) {
            let _ = std::fs::remove_file(&zip);
            return Err("The downloaded zip does not match its SHA-256 (corrupted download)".into());
        }
    }

    let _ = tx.send(RepoMsg::Progress("Unpacking…".into()));
    std::fs::create_dir_all(&tmp).map_err(|e| format!("Cannot unpack: {e}"))?;
    let mut cmd = Command::new("tar");
    cmd.arg("-xf").arg(&zip).arg("-C").arg(&tmp);
    hide_window(&mut cmd);
    let out = cmd.output().map_err(|e| format!("tar.exe not found: {e}"))?;
    if !out.status.success() {
        return Err(format!("Unpacking failed: {}", String::from_utf8_lossy(&out.stderr).trim()));
    }
    let inner = find_larp_root(&tmp, 3)
        .ok_or_else(|| "The archive has no bin\\larp.exe inside".to_string())?;
    copy_tree_keep(&inner, &root).map_err(|e| format!("Cannot copy the files: {e}"))?;
    let _ = std::fs::remove_dir_all(&tmp);
    let _ = std::fs::remove_file(&zip);
    let _ = std::fs::write(cnf_tag_path(v), format!("{}|{}", asset.tag, asset.name));
    Ok(root)
}

#[derive(Clone)]
struct GpuInfo {
    name: String,
    vram: Option<u64>,
}

#[derive(Clone, Default)]
struct SysInfo {
    gpus: Vec<GpuInfo>,
    ram: Option<u64>,
}

fn fmt_gb(bytes: u64) -> String {
    format!("{} GB", (bytes as f64 / 1_073_741_824.0).round() as u64)
}

fn detect_sysinfo() -> SysInfo {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let script = r#"
$reg = @{}
Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11cd-be10-08002be10318}\0*' -ErrorAction SilentlyContinue | ForEach-Object {
  $m = $_.'HardwareInformation.qwMemorySize'
  if ($m -is [byte[]]) { $m = [BitConverter]::ToUInt64($m, 0) }
  if ($m) { $reg[$_.DriverDesc] = [uint64]$m }
}
Get-CimInstance Win32_VideoController | ForEach-Object {
  $v = $reg[$_.Name]
  if (-not $v) { $v = $_.AdapterRAM }
  "GPU|$($_.Name)|$v"
}
"RAM|$((Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory)"
"#;
        let out = Command::new("powershell")
            .args(["-NoProfile", "-Command", script])
            .creation_flags(0x0800_0000)
            .output();
        if let Ok(o) = out {
            let mut info = SysInfo::default();
            for line in String::from_utf8_lossy(&o.stdout).lines() {
                let line = line.trim();
                if let Some(rest) = line.strip_prefix("GPU|") {
                    if let Some((name, mem)) = rest.rsplit_once('|') {
                        let name = name.trim().to_string();
                        if !name.is_empty() {
                            let vram = mem.trim().parse::<u64>().ok().filter(|v| *v > 0);
                            info.gpus.push(GpuInfo { name, vram });
                        }
                    }
                } else if let Some(rest) = line.strip_prefix("RAM|") {
                    info.ram = rest.trim().parse::<u64>().ok().filter(|v| *v > 0);
                }
            }
            return info;
        }
    }
    SysInfo::default()
}

fn load_icon() -> Option<egui::IconData> {
    let candidates = [base_dir().join("iresus.png"), PathBuf::from("iresus.png")];
    let bytes = candidates.iter().find_map(|p| std::fs::read(p).ok())?;
    let img = image::load_from_memory(&bytes).ok()?.into_rgba8();
    let (width, height) = img.dimensions();
    Some(egui::IconData { rgba: img.into_raw(), width, height })
}

fn apply_style(ctx: &egui::Context, p: &Palette, dark: bool) {
    let mut v = if dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    v.panel_fill = p.bg;
    v.window_fill = p.card;
    v.window_stroke = Stroke::new(1.0_f32, p.line);
    v.window_rounding = Rounding::same(12.0);
    v.menu_rounding = Rounding::same(10.0);
    v.extreme_bg_color = p.field;
    v.override_text_color = Some(p.text);
    v.selection.bg_fill = p.select_fill;
    v.selection.stroke = Stroke::new(1.0_f32, p.select_text);

    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.line);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text);

    v.widgets.inactive.bg_fill = p.field;
    v.widgets.inactive.weak_bg_fill = p.field;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.line);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text);

    v.widgets.hovered.bg_fill = p.field;
    v.widgets.hovered.weak_bg_fill = p.field;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.edge);
    v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.text);

    v.widgets.active.bg_fill = p.line;
    v.widgets.active.weak_bg_fill = p.line;
    v.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.edge);
    v.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.text);

    v.widgets.open.bg_fill = p.field;
    v.widgets.open.weak_bg_fill = p.field;
    v.widgets.open.bg_stroke = Stroke::new(1.0_f32, p.edge);

    let r = Rounding::same(8.0);
    v.widgets.noninteractive.rounding = r;
    v.widgets.inactive.rounding = r;
    v.widgets.hovered.rounding = r;
    v.widgets.active.rounding = r;
    v.widgets.open.rounding = r;

    let mut style = (*ctx.style()).clone();
    style.visuals = v;
    style.spacing.item_spacing = vec2(8.0, 8.0);
    style.spacing.button_padding = vec2(12.0, 6.0);
    style.spacing.interact_size = vec2(40.0, 28.0);
    ctx.set_style(style);
}

fn segmented(
    ui: &mut egui::Ui,
    p: &Palette,
    salt: &str,
    labels: &[&str],
    selected: usize,
    width: f32,
    height: f32,
) -> Option<usize> {
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), egui::Sense::hover());
    let painter = ui.painter().clone();
    painter.rect_filled(rect, Rounding::same(10.0), p.field);
    painter.rect_stroke(rect, Rounding::same(10.0), Stroke::new(1.0_f32, p.line));

    let n = labels.len().max(1) as f32;
    let seg_w = (width - 6.0) / n;
    let base = ui.id().with(salt);
    let mut clicked = None;
    for (i, label) in labels.iter().enumerate() {
        let r = Rect::from_min_size(
            Pos2::new(rect.left() + 3.0 + i as f32 * seg_w, rect.top() + 3.0),
            vec2(seg_w, height - 6.0),
        );
        let resp = ui.interact(r, base.with(i), egui::Sense::click());
        let is_sel = i == selected;
        if is_sel {
            painter.rect_filled(r, Rounding::same(8.0), p.accent);
        } else if resp.hovered() {
            painter.rect_filled(r, Rounding::same(8.0), p.line);
        }
        let color = if is_sel {
            p.select_text
        } else if resp.hovered() {
            p.text
        } else {
            p.muted
        };
        painter.text(r.center(), Align2::CENTER_CENTER, *label, FontId::proportional(12.5), color);
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if resp.clicked() {
            clicked = Some(i);
        }
    }
    clicked
}

fn card(ui: &mut egui::Ui, p: &Palette, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::none()
        .fill(p.card)
        .stroke(Stroke::new(1.0_f32, p.line))
        .rounding(Rounding::same(14.0))
        .inner_margin(egui::Margin::same(16.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 8.0;
            ui.label(RichText::new(title.to_uppercase()).size(10.5).strong().color(p.muted));
            add(ui);
        });
}

fn small_label(ui: &mut egui::Ui, p: &Palette, text: &str) {
    ui.label(RichText::new(text).size(12.0).color(p.muted));
}

fn draw_vendor_icons(
    painter: &egui::Painter,
    icons: &Icons,
    vendors: &[Vendor],
    x: f32,
    cy: f32,
    slots: usize,
) -> f32 {
    let size = 18.0;
    let gap = 3.0;
    let mut x = x;
    for slot in 0..slots {
        if let Some(tex) = vendors.get(slot).and_then(|v| icons.get(*v)) {
            let r = Rect::from_min_size(Pos2::new(x, cy - size / 2.0), vec2(size, size));
            painter.image(
                tex.id(),
                r,
                Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
        }
        x += size + gap;
    }
    x
}

fn draw_badge(painter: &egui::Painter, p: &Palette, right: f32, cy: f32, stable: bool, under: Color32) {
    let (label, color) = if stable { ("Stable", p.mint) } else { ("Unstable", AMBER) };
    let galley = painter.layout_no_wrap(label.to_string(), FontId::proportional(11.0), color);
    let bw = galley.size().x + 14.0;
    let bh = 17.0;
    let r = Rect::from_min_size(Pos2::new(right - bw, cy - bh / 2.0), vec2(bw, bh));
    painter.rect_filled(r, Rounding::same(8.5), under);
    painter.rect_filled(r, Rounding::same(8.5), color.gamma_multiply(0.18));
    painter.rect_stroke(r, Rounding::same(8.5), Stroke::new(1.0_f32, color.gamma_multiply(0.8)));
    painter.galley(
        Pos2::new(r.left() + 7.0, r.center().y - galley.size().y / 2.0),
        galley,
        color,
    );
}

const LAUNCHER_VERSION: &str = "1.1.0";
const LAUNCHER_REPO: &str = "https://github.com/impatient13/Iresus-Launcher";
const GAME_EXE_SHA256: &str = "e95020b2fa4a721db3df59fdecf75621730ac559d8835252f6c3b658d5a08993";
const WIN_W: f32 = 1280.0;
const WIN_H: f32 = 720.0;
const HERO_X: f32 = 240.0;

const TRACKER_URL: &str = "https://portwatch-vi.xyz/data/tracker.json";
const SITE_NEWS_URL: &str = "https://portwatch-vi.xyz/#news";
const NEWS_REFRESH: Duration = Duration::from_secs(15 * 60);

const BANNER_DARK_JPG: &[u8] = include_bytes!("assets/gta_banner_dark.jpg");
const BANNER_LIGHT_JPG: &[u8] = include_bytes!("assets/gta_banner_light.jpg");
const TITLE_TTF: &[u8] = include_bytes!("assets/title.ttf");
const LOGO_PNG: &[u8] = include_bytes!("../iresus.png");

#[derive(Deserialize, Default)]
struct Tracker {
    #[serde(default)]
    news: Vec<NewsItem>,
}

#[derive(Deserialize, Clone, Default)]
struct NewsItem {
    #[serde(default)]
    id: String,
    #[serde(default)]
    date: String,
    #[serde(default, rename = "publishedAt")]
    published_at: Option<String>,
    #[serde(default)]
    category: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    dek: String,
}

impl NewsItem {
    fn sort_key(&self) -> String {
        self.published_at.clone().unwrap_or_else(|| self.date.clone())
    }

    fn url(&self) -> String {
        if self.id.is_empty() {
            SITE_NEWS_URL.to_string()
        } else {
            format!("https://portwatch-vi.xyz/news/{}.html", self.id)
        }
    }

    fn pretty_date(&self) -> String {
        const MONTHS: [&str; 12] = [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ];
        let mut it = self.date.split('-');
        match (it.next(), it.next(), it.next()) {
            (Some(y), Some(m), Some(d)) => match m.parse::<usize>() {
                Ok(m) if (1..=12).contains(&m) => {
                    format!("{} {} {}", d.trim_start_matches('0'), MONTHS[m - 1], y)
                }
                _ => self.date.clone(),
            },
            _ => self.date.clone(),
        }
    }
}

fn fetch_latest_news() -> Result<NewsItem, String> {
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(10))
        .user_agent(concat!("IresusLauncher/", env!("CARGO_PKG_VERSION")))
        .build();
    let body = agent
        .get(TRACKER_URL)
        .call()
        .map_err(|e| e.to_string())?
        .into_string()
        .map_err(|e| e.to_string())?;
    let data: Tracker = serde_json::from_str(&body).map_err(|e| e.to_string())?;
    data.news
        .into_iter()
        .filter(|n| !n.title.is_empty())
        .max_by_key(|n| n.sort_key())
        .ok_or_else(|| "no news in tracker.json".to_string())
}

enum NewsState {
    Loading,
    Ready(NewsItem),
    Failed,
}

fn category_color(p: &Palette, cat: &str) -> Color32 {
    match cat {
        "Takedown" | "Legal" => p.coral,
        "Leak" | "Safety" | "Security" => AMBER,
        _ => p.accent_edge,
    }
}

const TITLE: &str = "IRESUS LAUNCHER";
const TITLE_SIZE: f32 = 120.0;
const TITLE_TOP: f32 = 152.0;
const CAP_TOP_OFF: f32 = 0.317 * TITLE_SIZE;
const CAP_H: f32 = 0.859 * TITLE_SIZE;
const FLOOR_Y: f32 = 510.0;
const MASCOT_H: f32 = 116.0;
const FOOT_H: f32 = 0.063;
const INK: Color32 = Color32::from_rgb(28, 28, 30);
const GRAVITY: f32 = 1500.0;
const CARRY_SCALE: f32 = 0.38;

fn title_font(size: f32) -> FontId {
    FontId::new(size, egui::FontFamily::Name("title".into()))
}

fn compute_title_slots(painter: &Painter, x0: f32) -> (Vec<(char, f32, f32)>, f32) {
    let font = title_font(TITLE_SIZE);
    let mut out = Vec::new();
    let mut prefix = String::new();
    let mut row_h = TITLE_SIZE * 1.5;
    for c in TITLE.chars() {
        prefix.push(c);
        let full = painter.layout_no_wrap(prefix.clone(), font.clone(), Color32::WHITE);
        let one = painter.layout_no_wrap(c.to_string(), font.clone(), Color32::WHITE);
        row_h = full.size().y;
        out.push((c, x0 + full.size().x - one.size().x, one.size().x));
    }
    (out, row_h)
}

fn draw_letter(painter: &Painter, ch: char, size: f32, center: Pos2, angle: f32, color: Color32) {
    let font = title_font(size);
    let text = ch.to_string();
    let shadow = Color32::from_black_alpha((color.a() as f32 * 0.5) as u8);
    let rot = egui::emath::Rot2::from_angle(angle);
    for (off, col) in [(vec2(0.0, 5.0), shadow), (vec2(0.0, 0.0), color)] {
        let galley = painter.layout_no_wrap(text.clone(), font.clone(), col);
        let half = galley.size() * 0.5;
        let pos = center + off - rot * half;
        painter.add(egui::epaint::TextShape::new(pos, galley, col).with_angle(angle));
    }
}

fn draw_tex_rot(painter: &Painter, id: egui::TextureId, center: Pos2, size: egui::Vec2, angle: f32, color: Color32) {
    let rot = egui::emath::Rot2::from_angle(angle);
    let hs = size * 0.5;
    let corners = [vec2(-hs.x, -hs.y), vec2(hs.x, -hs.y), vec2(hs.x, hs.y), vec2(-hs.x, hs.y)];
    let uvs = [Pos2::new(0.0, 0.0), Pos2::new(1.0, 0.0), Pos2::new(1.0, 1.0), Pos2::new(0.0, 1.0)];
    let mut mesh = egui::Mesh::with_texture(id);
    for k in 0..4 {
        mesh.vertices.push(egui::epaint::Vertex {
            pos: center + rot * corners[k],
            uv: uvs[k],
            color,
        });
    }
    mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
    painter.add(Shape::mesh(mesh));
}

fn draw_icon_group(
    painter: &Painter,
    icons: &Icons,
    vendors: &[Vendor],
    center: Pos2,
    size: f32,
    angle: f32,
    alpha: f32,
) {
    let n = vendors.len();
    let rot = egui::emath::Rot2::from_angle(angle);
    for (k, v) in vendors.iter().enumerate() {
        if let Some(tex) = icons.get(*v) {
            let off = (k as f32 - (n as f32 - 1.0) * 0.5) * (size + 4.0);
            draw_tex_rot(
                painter,
                tex.id(),
                center + rot * vec2(off, 0.0),
                vec2(size, size),
                angle,
                Color32::WHITE.gamma_multiply(alpha),
            );
        }
    }
}

const MASCOT_HEAD_PNG: &[u8] = include_bytes!("assets/mascot_head.png");
const MASCOT_TORSO_PNG: &[u8] = include_bytes!("assets/mascot_torso.png");
const MASCOT_ARM_PNG: &[u8] = include_bytes!("assets/mascot_arm.png");
const MASCOT_LEG_PNG: &[u8] = include_bytes!("assets/mascot_leg.png");
const MASCOT_FOOT_PNG: &[u8] = include_bytes!("assets/mascot_foot.png");

const TEX_TO_PX: f32 = MASCOT_H / 232.0;

struct Sprites {
    head: TextureHandle,
    torso: TextureHandle,
    arm: TextureHandle,
    leg: TextureHandle,
    foot: TextureHandle,
}

impl Sprites {
    fn load(ctx: &egui::Context) -> Option<Self> {
        let mk = |name: &str, bytes: &[u8]| -> Option<TextureHandle> {
            let img = image::load_from_memory(bytes).ok()?.into_rgba8();
            let (w, h) = img.dimensions();
            let ci = ColorImage::from_rgba_unmultiplied([w as usize, h as usize], img.as_raw());
            Some(ctx.load_texture(name, ci, TextureOptions::LINEAR))
        };
        Some(Self {
            head: mk("mascot_head", MASCOT_HEAD_PNG)?,
            torso: mk("mascot_torso", MASCOT_TORSO_PNG)?,
            arm: mk("mascot_arm", MASCOT_ARM_PNG)?,
            leg: mk("mascot_leg", MASCOT_LEG_PNG)?,
            foot: mk("mascot_foot", MASCOT_FOOT_PNG)?,
        })
    }
}

fn draw_sprite(
    painter: &Painter,
    tex: &TextureHandle,
    at: Pos2,
    pivot: egui::Vec2,
    angle: f32,
    xscale: f32,
    flip: bool,
    tint: Color32,
) {
    let size = tex.size_vec2() * TEX_TO_PX;
    let px = if flip { 1.0 - pivot.x } else { pivot.x };
    let rot = egui::emath::Rot2::from_angle(angle);
    let (x0, x1) = (-px * size.x * xscale, (1.0 - px) * size.x * xscale);
    let (y0, y1) = (-pivot.y * size.y, (1.0 - pivot.y) * size.y);
    let corners = [vec2(x0, y0), vec2(x1, y0), vec2(x1, y1), vec2(x0, y1)];
    let (ul, ur) = if flip { (1.0, 0.0) } else { (0.0, 1.0) };
    let uvs = [Pos2::new(ul, 0.0), Pos2::new(ur, 0.0), Pos2::new(ur, 1.0), Pos2::new(ul, 1.0)];
    let mut mesh = egui::Mesh::with_texture(tex.id());
    for k in 0..4 {
        mesh.vertices.push(egui::epaint::Vertex {
            pos: at + rot * corners[k],
            uv: uvs[k],
            color: tint,
        });
    }
    mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
    painter.add(Shape::mesh(mesh));
}

fn draw_limb(
    painter: &Painter,
    tex: &TextureHandle,
    root: Pos2,
    mid: Pos2,
    end: Pos2,
    pad_start: f32,
    pad_end: f32,
    flip: bool,
    tint: Color32,
) {
    let width = tex.size_vec2().x * TEX_TO_PX;
    let unit = |v: egui::Vec2| if v.length() > 0.01 { v.normalized() } else { vec2(0.0, 1.0) };
    let a = root.to_vec2() - unit(mid - root) * pad_start;
    let c = end.to_vec2() + unit(end - mid) * pad_end;
    let m = mid.to_vec2();
    let ctrl = m * 2.0 - (a + c) * 0.5;
    const N: usize = 10;
    let (ul, ur) = if flip { (1.0, 0.0) } else { (0.0, 1.0) };
    let mut mesh = egui::Mesh::with_texture(tex.id());
    for i in 0..=N {
        let t = i as f32 / N as f32;
        let it = 1.0 - t;
        let p = a * (it * it) + ctrl * (2.0 * it * t) + c * (t * t);
        let tan = (ctrl - a) * (2.0 * it) + (c - ctrl) * (2.0 * t);
        let d = unit(tan);
        let nrm = vec2(-d.y, d.x) * (width * 0.5);
        mesh.vertices.push(egui::epaint::Vertex { pos: (p + nrm).to_pos2(), uv: Pos2::new(ul, t), color: tint });
        mesh.vertices.push(egui::epaint::Vertex { pos: (p - nrm).to_pos2(), uv: Pos2::new(ur, t), color: tint });
    }
    for i in 0..N {
        let k = (2 * i) as u32;
        mesh.indices.extend_from_slice(&[k, k + 1, k + 2, k + 1, k + 3, k + 2]);
    }
    painter.add(Shape::mesh(mesh));
}

#[allow(dead_code)]
fn capsule(painter: &Painter, a: Pos2, b: Pos2, r: f32, col: Color32) {
    if (b - a).length() > 0.01 {
        painter.line_segment([a, b], Stroke::new(r * 2.0, col));
    }
    painter.circle_filled(a, r, col);
    painter.circle_filled(b, r, col);
}

fn lerp2(a: egui::Vec2, b: egui::Vec2, k: f32) -> egui::Vec2 {
    a + (b - a) * k
}

fn ik2(root: Pos2, target: Pos2, l1: f32, l2: f32, pref: egui::Vec2) -> (Pos2, Pos2) {
    let d = target - root;
    let len = d.length();
    let dist = len.clamp(0.02, (l1 + l2) * 0.999);
    let dir = if len > 0.0001 { d / len } else { vec2(0.0, 1.0) };
    let end = root + dir * dist;
    let cosa = ((l1 * l1 + dist * dist - l2 * l2) / (2.0 * l1 * dist)).clamp(-1.0, 1.0);
    let a = cosa.acos();
    let base = dir.y.atan2(dir.x);
    let m1 = root + vec2((base + a).cos(), (base + a).sin()) * l1;
    let m2 = root + vec2((base - a).cos(), (base - a).sin()) * l1;
    let mid = root + (end - root) * 0.5;
    let s1 = (m1 - mid).dot(pref);
    let s2 = (m2 - mid).dot(pref);
    (if s1 >= s2 { m1 } else { m2 }, end)
}

fn ik2_turn(root: Pos2, target: Pos2, l1: f32, l2: f32, pref: egui::Vec2, face: f32) -> (Pos2, Pos2) {
    let (mid, end) = ik2(root, target, l1, l2, pref);
    let w = (face.abs() * 3.0).clamp(0.0, 1.0);
    let line_mid = root + (end - root) * 0.5;
    (line_mid + (mid - line_mid) * w, end)
}

fn gait_foot(c: f32, a: f32, lift: f32) -> (f32, f32) {
    let c = c.rem_euclid(1.0);
    if c < 0.5 {
        let s = c / 0.5;
        let e = s * s * (3.0 - 2.0 * s);
        (-a + 2.0 * a * e, lift * (PI * s).sin())
    } else {
        let s = (c - 0.5) / 0.5;
        (a - 2.0 * a * s, 0.0)
    }
}

#[derive(Clone, Copy)]
struct Pose {
    pelvis_h: f32,
    lean: f32,
    head_tilt: f32,
    mouth: f32,
    open: f32,
    hand_l: egui::Vec2,
    hand_r: egui::Vec2,
    foot_l: egui::Vec2,
    foot_r: egui::Vec2,
}

impl Pose {
    fn stand() -> Self {
        Self {
            pelvis_h: 0.335,
            lean: 0.0,
            head_tilt: 0.0,
            mouth: 0.2,
            open: 0.0,
            hand_l: vec2(-0.03, 0.27),
            hand_r: vec2(0.03, 0.27),
            foot_l: vec2(-0.045, 0.0),
            foot_r: vec2(0.045, 0.0),
        }
    }

    fn approach(&mut self, t: &Pose, k: f32) {
        self.pelvis_h += (t.pelvis_h - self.pelvis_h) * k;
        self.lean += (t.lean - self.lean) * k;
        self.head_tilt += (t.head_tilt - self.head_tilt) * k;
        self.mouth += (t.mouth - self.mouth) * k;
        self.open += (t.open - self.open) * k;
        self.hand_l += (t.hand_l - self.hand_l) * k;
        self.hand_r += (t.hand_r - self.hand_r) * k;
        self.foot_l += (t.foot_l - self.foot_l) * k;
        self.foot_r += (t.foot_r - self.foot_r) * k;
    }
}

#[allow(dead_code)]
#[derive(Clone, Copy)]
struct Skel {
    face: f32,
    head_a: Pos2,
    head_b: Pos2,
    head_c: Pos2,
    head_rot: egui::emath::Rot2,
    torso_a: Pos2,
    torso_b: Pos2,
    chest: Pos2,
    torso_base: Pos2,
    torso_ang: f32,
    neck: Pos2,
    head_ang: f32,
    sh_l: Pos2,
    sh_r: Pos2,
    el_l: Pos2,
    el_r: Pos2,
    hand_l: Pos2,
    hand_r: Pos2,
    hip_l: Pos2,
    hip_r: Pos2,
    knee_l: Pos2,
    knee_r: Pos2,
    foot_l: Pos2,
    foot_r: Pos2,
}

fn compute_skel(root: Pos2, p: &Pose, face: f32) -> Skel {
    let u = MASCOT_H;
    let fx = |x: f32| x * face;
    let pelvis = Pos2::new(root.x, root.y - p.pelvis_h * u);
    let rot = egui::emath::Rot2::from_angle(p.lean * face);
    let tp = |lx: f32, ly: f32| pelvis + rot * vec2(fx(lx) * u, ly * u);

    let torso_a = tp(0.0, -0.06);
    let torso_b = tp(0.0, -0.25);
    let chest = tp(0.0, -0.19);
    let torso_base = tp(0.0, 0.02);
    let sh_l = tp(-0.07, -0.28);
    let sh_r = tp(0.07, -0.28);
    let neck = tp(0.0, -0.296);
    let head_ang = (p.lean + p.head_tilt) * face;
    let head_rot = egui::emath::Rot2::from_angle(head_ang);
    let head_a = neck + head_rot * vec2(0.0, -0.10 * u);
    let head_b = neck + head_rot * vec2(0.0, -0.28 * u);
    let head_c = neck + head_rot * vec2(0.0, -0.214 * u);

    let hl_t = sh_l + vec2(fx(p.hand_l.x) * u, p.hand_l.y * u);
    let hr_t = sh_r + vec2(fx(p.hand_r.x) * u, p.hand_r.y * u);
    let la = 0.145 * u;
    let (el_l, hand_l) = ik2_turn(sh_l, hl_t, la, la, vec2(fx(-0.8), 0.5), face);
    let (el_r, hand_r) = ik2_turn(sh_r, hr_t, la, la, vec2(fx(0.8), 0.5), face);

    let hip_l = pelvis + vec2(fx(-0.04) * u, 0.0);
    let hip_r = pelvis + vec2(fx(0.04) * u, 0.0);
    let fl_t = Pos2::new(pelvis.x + fx(p.foot_l.x) * u, root.y - (FOOT_H + p.foot_l.y) * u);
    let fr_t = Pos2::new(pelvis.x + fx(p.foot_r.x) * u, root.y - (FOOT_H + p.foot_r.y) * u);
    let ll = 0.15 * u;
    let (knee_l, foot_l) = ik2_turn(hip_l, fl_t, ll, ll, vec2(face, -0.15), face);
    let (knee_r, foot_r) = ik2_turn(hip_r, fr_t, ll, ll, vec2(face, -0.15), face);

    Skel {
        face,
        head_a,
        head_b,
        head_c,
        head_rot,
        torso_a,
        torso_b,
        chest,
        torso_base,
        torso_ang: p.lean * face,
        neck,
        head_ang,
        sh_l,
        sh_r,
        el_l,
        el_r,
        hand_l,
        hand_r,
        hip_l,
        hip_r,
        knee_l,
        knee_r,
        foot_l,
        foot_r,
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Gait {
    Normal,
    Run,
    Sneak,
    Heavy,
    Bouncy,
}

struct GaitP {
    v: f32,
    a: f32,
    lf: f32,
    arm: f32,
    lean: f32,
    crouch: f32,
    bounce: f32,
}

fn gait_p(g: Gait) -> GaitP {
    match g {
        Gait::Normal => GaitP { v: 110.0, a: 0.11, lf: 0.05, arm: 0.08, lean: 0.04, crouch: 0.0, bounce: 0.0 },
        Gait::Run => GaitP { v: 250.0, a: 0.15, lf: 0.10, arm: 0.14, lean: 0.20, crouch: 0.035, bounce: 0.02 },
        Gait::Sneak => GaitP { v: 70.0, a: 0.07, lf: 0.035, arm: 0.0, lean: 0.14, crouch: 0.07, bounce: 0.0 },
        Gait::Heavy => GaitP { v: 80.0, a: 0.07, lf: 0.03, arm: 0.0, lean: -0.06, crouch: 0.02, bounce: 0.0 },
        Gait::Bouncy => GaitP { v: 130.0, a: 0.09, lf: 0.09, arm: 0.10, lean: 0.0, crouch: 0.0, bounce: 0.05 },
    }
}

struct Geo<'a> {
    slots: &'a [(char, f32, f32)],
    row_h: f32,
    combo_icon: Option<Pos2>,
    n_icons: usize,
    x_min: f32,
    x_max: f32,
}

impl<'a> Geo<'a> {
    fn stand_y(&self) -> f32 {
        TITLE_TOP + CAP_TOP_OFF
    }
    fn slot_center(&self, i: usize) -> Pos2 {
        self.slots
            .get(i)
            .map(|&(_, x, w)| Pos2::new(x + w * 0.5, TITLE_TOP + self.row_h * 0.5))
            .unwrap_or(Pos2::ZERO)
    }
    fn icon_center(&self) -> Option<Pos2> {
        if self.n_icons == 0 {
            return None;
        }
        let n = self.n_icons as f32;
        self.combo_icon
            .map(|p| Pos2::new(p.x + (n * 18.0 + (n - 1.0) * 3.0) * 0.5, p.y))
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Ev {
    PushLetter,
    PickLetter,
    PlaceLetter,
    GrabIcon,
    PlaceIcon,
    PickIcon,
    ReturnIcon,
}

#[derive(Clone, Copy, PartialEq)]
enum Act {
    Idle,
    Sit,
    Sleep,
    Wave,
    Dance,
    Stretch,
    Look,
    Push,
    Peek,
    Bend,
    Place,
    Cheer,
    Snicker,
    Hop,
}

#[allow(dead_code)]
#[derive(Clone, Copy)]
enum Step {
    WalkTo(f32),
    WalkToObj,
    Wait(f32),
    Gait(Gait),
    Act { act: Act, secs: f32, ev: Option<Ev> },
    Jump { to: Pos2, height: f32, dur: f32, ev: Option<Ev> },
    Do(Ev),
}

#[derive(Clone, Copy)]
struct JumpState {
    from: Pos2,
    to: Pos2,
    height: f32,
    dur: f32,
    t: f32,
    ev: Option<Ev>,
    fired: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum LState {
    Falling,
    Resting,
    Carried,
    Returning,
}

struct FallenLetter {
    idx: usize,
    ch: char,
    w: f32,
    center: Pos2,
    vel: egui::Vec2,
    rot: f32,
    rot_vel: f32,
    target_rot: f32,
    scale: f32,
    state: LState,
    ret_t: f32,
    ret_from: Pos2,
    ret_rot: f32,
}

#[derive(Clone, Copy)]
enum IconState {
    Home,
    Carried,
    Placed { pos: Pos2, rot: f32 },
    Returning { k: f32, from: Pos2 },
}

#[derive(Clone, Copy, PartialEq)]
enum Carry {
    Nothing,
    Letter,
    Icon,
}

struct Mascot {
    pos: Pos2,
    started: bool,
    now: f32,
    queue: VecDeque<Step>,
    cur: Option<Step>,
    wait: f32,
    jump: Option<JumpState>,
    jump_wind: f32,
    phase: f32,
    moving: bool,
    walk_w: f32,
    face: f32,
    face_s: f32,
    land: f32,
    gait: Gait,
    act: Act,
    act_t: f32,
    act_secs: f32,
    act_ev: Option<Ev>,
    pose: Pose,
    fin: Pose,
    skel: Skel,
    look: egui::Vec2,
    cursor: Option<Pos2>,
    blink: f32,
    next_blink: f32,
    eye_open: f32,
    next_stunt: f32,
    in_stunt: bool,
    stunt_idx: u32,
    last_idle: u32,
    target_letter: usize,
    carry: Carry,
    letter: Option<FallenLetter>,
    icon: IconState,
    icon_pos: Pos2,
    placed_at: f32,
    rng: u32,
}

impl Mascot {
    fn new() -> Self {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.subsec_nanos())
            .unwrap_or(12345)
            | 1;
        let start = Pos2::new(300.0, FLOOR_Y);
        Self {
            pos: start,
            started: false,
            now: 0.0,
            queue: VecDeque::new(),
            cur: None,
            wait: 0.0,
            jump: None,
            jump_wind: 0.0,
            phase: 0.0,
            moving: false,
            walk_w: 0.0,
            face: 1.0,
            face_s: 1.0,
            land: 0.0,
            gait: Gait::Normal,
            act: Act::Idle,
            act_t: 0.0,
            act_secs: 0.0,
            act_ev: None,
            pose: Pose::stand(),
            fin: Pose::stand(),
            skel: compute_skel(start, &Pose::stand(), 1.0),
            look: egui::Vec2::ZERO,
            cursor: None,
            blink: 0.0,
            next_blink: 2.0,
            eye_open: 1.0,
            next_stunt: 0.0,
            in_stunt: false,
            stunt_idx: 0,
            last_idle: 99,
            target_letter: 0,
            carry: Carry::Nothing,
            letter: None,
            icon: IconState::Home,
            icon_pos: start,
            placed_at: 0.0,
            rng: seed,
        }
    }

    fn rand_u32(&mut self) -> u32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        x
    }

    fn rand01(&mut self) -> f32 {
        (self.rand_u32() >> 8) as f32 / (1u32 << 24) as f32
    }

    fn icons_home(&self) -> bool {
        matches!(self.icon, IconState::Home)
    }

    fn letter_detached(&self, i: usize) -> bool {
        self.letter.as_ref().map_or(false, |l| l.idx == i)
    }

    fn eff_gait(&self) -> Gait {
        match self.carry {
            Carry::Letter => Gait::Heavy,
            Carry::Icon => Gait::Sneak,
            Carry::Nothing => self.gait,
        }
    }

    fn obj_x(&self) -> Option<f32> {
        if let Some(l) = &self.letter {
            if l.state == LState::Resting {
                return Some(l.center.x);
            }
        }
        if let IconState::Placed { pos, .. } = self.icon {
            return Some(pos.x);
        }
        None
    }

    fn update(&mut self, dt: f32, t: f32, g: &Geo, cursor: Option<Pos2>) {
        self.now = t;
        self.cursor = cursor;
        if !self.started {
            self.started = true;
            self.pos = Pos2::new(g.x_min + 40.0, FLOOR_Y);
            self.next_stunt = t + 7.0;
        }
        self.land = (self.land - dt).max(0.0);

        if self.cur.is_none() {
            if self.queue.is_empty() {
                self.plan(t, g);
            }
            if let Some(s) = self.queue.pop_front() {
                self.begin(s, g);
            }
        }
        if let Some(s) = self.cur {
            self.run(s, dt, g);
        }

        self.animate(dt, t);
        self.update_letter(dt, g);
        self.update_icon(dt);
    }

    fn plan(&mut self, t: f32, g: &Geo) {
        if self.in_stunt {
            self.in_stunt = false;
            self.next_stunt = t + 9.0 + self.rand01() * 7.0;
        }
        if t >= self.next_stunt && !g.slots.is_empty() {
            self.in_stunt = true;
            self.stunt_idx += 1;
            let icon_ok = g.icon_center().is_some() && matches!(self.icon, IconState::Home);
            if self.stunt_idx % 2 == 1 || !icon_ok {
                self.plan_letter(g);
            } else {
                self.plan_icon(g);
            }
            return;
        }
        self.plan_idle(g);
    }

    fn plan_idle(&mut self, g: &Geo) {
        let mut pick = self.rand_u32() % 9;
        if pick == self.last_idle {
            pick = (pick + 1) % 9;
        }
        self.last_idle = pick;
        let x = g.x_min + self.rand01() * (g.x_max - g.x_min);
        let r = self.rand01();
        let q = &mut self.queue;
        match pick {
            0 | 1 => {
                let gait = if r < 0.4 {
                    Gait::Normal
                } else if r < 0.7 {
                    Gait::Run
                } else {
                    Gait::Bouncy
                };
                q.push_back(Step::Gait(gait));
                q.push_back(Step::WalkTo(x));
                q.push_back(Step::Gait(Gait::Normal));
            }
            2 => {
                q.push_back(Step::Wait(0.3));
                q.push_back(Step::Act { act: Act::Sit, secs: 4.0 + r * 3.0, ev: None });
            }
            3 => {
                q.push_back(Step::Wait(0.3));
                q.push_back(Step::Act { act: Act::Wave, secs: 2.4, ev: None });
            }
            4 => {
                q.push_back(Step::Act { act: Act::Dance, secs: 3.6, ev: None });
            }
            5 => {
                q.push_back(Step::Act { act: Act::Stretch, secs: 2.6, ev: None });
            }
            6 => {
                q.push_back(Step::Act { act: Act::Look, secs: 3.2, ev: None });
            }
            7 => {
                q.push_back(Step::Wait(0.2));
                q.push_back(Step::Act { act: Act::Sleep, secs: 6.5, ev: None });
            }
            _ => {
                q.push_back(Step::Act { act: Act::Hop, secs: 2.2, ev: None });
                q.push_back(Step::Gait(Gait::Run));
                q.push_back(Step::WalkTo(x));
                q.push_back(Step::Gait(Gait::Normal));
            }
        }
    }

    fn plan_letter(&mut self, g: &Geo) {
        let n = g.slots.len();
        let mut idx = (self.rand_u32() as usize) % n;
        for _ in 0..n {
            if g.slots[idx].0 != ' ' {
                break;
            }
            idx = (idx + 1) % n;
        }
        let (_, lx, lw) = g.slots[idx];
        let left_ok = idx > 0 && g.slots[idx - 1].0 != ' ';
        let stand_x = if left_ok { lx - 8.0 } else { lx + lw + 8.0 };
        self.target_letter = idx;
        let sy = g.stand_y();
        let up = Step::Jump { to: Pos2::new(stand_x, sy), height: 90.0, dur: 1.0, ev: None };
        let down = Step::Jump { to: Pos2::new(stand_x, FLOOR_Y), height: 40.0, dur: 0.9, ev: None };
        let q = &mut self.queue;
        q.push_back(Step::Gait(Gait::Run));
        q.push_back(Step::WalkTo(stand_x));
        q.push_back(Step::Gait(Gait::Normal));
        q.push_back(Step::Wait(0.2));
        q.push_back(up);
        q.push_back(Step::Wait(0.3));
        q.push_back(Step::Act { act: Act::Snicker, secs: 0.9, ev: None });
        q.push_back(Step::Act { act: Act::Push, secs: 0.8, ev: Some(Ev::PushLetter) });
        q.push_back(Step::Act { act: Act::Peek, secs: 1.6, ev: None });
        q.push_back(down);
        q.push_back(Step::WalkToObj);
        q.push_back(Step::Act { act: Act::Bend, secs: 1.0, ev: Some(Ev::PickLetter) });
        q.push_back(Step::Wait(0.3));
        q.push_back(Step::WalkTo(stand_x));
        q.push_back(up);
        q.push_back(Step::Act { act: Act::Place, secs: 0.9, ev: Some(Ev::PlaceLetter) });
        q.push_back(Step::Act { act: Act::Cheer, secs: 1.4, ev: None });
        q.push_back(down);
    }

    fn plan_icon(&mut self, g: &Geo) {
        let Some(ic) = g.icon_center() else {
            return;
        };
        let spot = 760.0 + self.rand01() * 300.0;
        let away = if spot > 900.0 { spot - 260.0 } else { spot + 260.0 };
        let hop = |ev: Ev| Step::Jump { to: Pos2::new(ic.x, FLOOR_Y), height: 80.0, dur: 0.6, ev: Some(ev) };
        let q = &mut self.queue;
        q.push_back(Step::WalkTo(ic.x));
        q.push_back(Step::Act { act: Act::Look, secs: 1.2, ev: None });
        q.push_back(hop(Ev::GrabIcon));
        q.push_back(Step::Act { act: Act::Snicker, secs: 1.0, ev: None });
        q.push_back(Step::WalkTo(spot));
        q.push_back(Step::Act { act: Act::Bend, secs: 0.9, ev: Some(Ev::PlaceIcon) });
        q.push_back(Step::Act { act: Act::Cheer, secs: 1.0, ev: None });
        q.push_back(Step::Gait(Gait::Bouncy));
        q.push_back(Step::WalkTo(away));
        q.push_back(Step::Gait(Gait::Normal));
        q.push_back(Step::Act { act: Act::Sit, secs: 4.5, ev: None });
        q.push_back(Step::WalkToObj);
        q.push_back(Step::Act { act: Act::Bend, secs: 0.9, ev: Some(Ev::PickIcon) });
        q.push_back(Step::WalkTo(ic.x));
        q.push_back(Step::Wait(0.2));
        q.push_back(hop(Ev::ReturnIcon));
        q.push_back(Step::Act { act: Act::Cheer, secs: 1.2, ev: None });
    }

    fn face_slot(&mut self, g: &Geo) {
        if let Some(&(_, x, w)) = g.slots.get(self.target_letter) {
            self.face = if x + w * 0.5 >= self.pos.x { 1.0 } else { -1.0 };
        }
    }

    fn begin(&mut self, s: Step, g: &Geo) {
        self.cur = Some(s);
        match s {
            Step::Wait(sec) => {
                self.wait = sec;
                self.moving = false;
            }
            Step::Gait(gt) => {
                self.gait = gt;
                self.cur = None;
            }
            Step::Act { act, secs, ev } => {
                self.act = act;
                self.act_t = 0.0;
                self.act_secs = secs;
                self.act_ev = ev;
                self.moving = false;
                if matches!(act, Act::Push | Act::Peek | Act::Place) {
                    self.face_slot(g);
                }
            }
            Step::Jump { to, height, dur, ev } => {
                if (to.x - self.pos.x).abs() > 2.0 {
                    self.face = if to.x >= self.pos.x { 1.0 } else { -1.0 };
                }
                self.jump = Some(JumpState { from: self.pos, to, height, dur, t: 0.0, ev, fired: false });
                self.jump_wind = 0.16;
                self.moving = false;
            }
            _ => {}
        }
    }

    fn finish(&mut self) {
        self.cur = None;
        self.moving = false;
    }

    fn run(&mut self, s: Step, dt: f32, g: &Geo) {
        match s {
            Step::WalkTo(x) => {
                if self.walk_toward(x, dt) {
                    self.finish();
                }
            }
            Step::WalkToObj => {
                let x = match self.obj_x() {
                    Some(ox) => {
                        let dir = if ox >= self.pos.x { 1.0 } else { -1.0 };
                        ox - dir * 24.0
                    }
                    None => self.pos.x,
                };
                if self.walk_toward(x, dt) {
                    if let Some(ox) = self.obj_x() {
                        self.face = if ox >= self.pos.x { 1.0 } else { -1.0 };
                    }
                    self.finish();
                }
            }
            Step::Wait(_) => {
                self.wait -= dt;
                if self.wait <= 0.0 {
                    self.finish();
                }
            }
            Step::Gait(_) => {
                self.finish();
            }
            Step::Act { secs, .. } => {
                self.act_t += dt;
                if let Some(ev) = self.act_ev {
                    if self.act_t >= secs * 0.5 {
                        self.act_ev = None;
                        self.fire(ev, g);
                    }
                }
                if self.act_t >= secs {
                    self.act = Act::Idle;
                    self.act_ev = None;
                    self.finish();
                }
            }
            Step::Jump { .. } => {
                if self.jump_wind > 0.0 {
                    self.jump_wind -= dt;
                    return;
                }
                if let Some(mut j) = self.jump {
                    j.t += dt;
                    let u = (j.t / j.dur).clamp(0.0, 1.0);
                    self.pos = Pos2::new(
                        j.from.x + (j.to.x - j.from.x) * u,
                        j.from.y + (j.to.y - j.from.y) * u - 4.0 * j.height * u * (1.0 - u),
                    );
                    if !j.fired && u >= 0.5 {
                        j.fired = true;
                        if let Some(ev) = j.ev {
                            self.fire(ev, g);
                        }
                    }
                    if u >= 1.0 {
                        self.pos = j.to;
                        self.land = 0.2;
                        self.jump = None;
                        self.finish();
                    } else {
                        self.jump = Some(j);
                    }
                } else {
                    self.finish();
                }
            }
            Step::Do(ev) => {
                self.fire(ev, g);
                self.finish();
            }
        }
    }

    fn walk_toward(&mut self, x: f32, dt: f32) -> bool {
        let gp = gait_p(self.eff_gait());
        let dx = x - self.pos.x;
        let step = gp.v * dt;
        if dx.abs() > 0.5 {
            self.face = if dx >= 0.0 { 1.0 } else { -1.0 };
        }
        if dx.abs() <= step {
            self.pos.x = x;
            self.moving = false;
            true
        } else {
            self.pos.x += self.face * step;
            self.phase += dt * gp.v / (4.0 * gp.a * MASCOT_H) * TAU;
            self.moving = true;
            false
        }
    }

    fn fire(&mut self, ev: Ev, g: &Geo) {
        match ev {
            Ev::PushLetter => {
                if let Some(&(ch, x, w)) = g.slots.get(self.target_letter) {
                    let dir = if x + w * 0.5 >= self.pos.x { 1.0 } else { -1.0 };
                    self.letter = Some(FallenLetter {
                        idx: self.target_letter,
                        ch,
                        w,
                        center: g.slot_center(self.target_letter),
                        vel: egui::Vec2::new(dir * 140.0, -260.0),
                        rot: 0.0,
                        rot_vel: dir * 3.2,
                        target_rot: 0.0,
                        scale: 1.0,
                        state: LState::Falling,
                        ret_t: 0.0,
                        ret_from: Pos2::ZERO,
                        ret_rot: 0.0,
                    });
                }
            }
            Ev::PickLetter => {
                if let Some(l) = &mut self.letter {
                    if l.state == LState::Resting {
                        l.state = LState::Carried;
                        self.carry = Carry::Letter;
                    }
                }
            }
            Ev::PlaceLetter => {
                if let Some(l) = &mut self.letter {
                    l.state = LState::Returning;
                    l.ret_t = 0.0;
                    l.ret_from = l.center;
                    l.ret_rot = l.rot;
                }
                self.carry = Carry::Nothing;
            }
            Ev::GrabIcon => {
                if let Some(c) = g.icon_center() {
                    self.icon_pos = c;
                    self.icon = IconState::Carried;
                    self.carry = Carry::Icon;
                }
            }
            Ev::PlaceIcon => {
                if matches!(self.icon, IconState::Carried) {
                    self.icon = IconState::Placed {
                        pos: Pos2::new(self.pos.x + self.face * 26.0, FLOOR_Y - 14.0),
                        rot: 0.2,
                    };
                    self.placed_at = self.now;
                }
                self.carry = Carry::Nothing;
            }
            Ev::PickIcon => {
                if let IconState::Placed { pos, .. } = self.icon {
                    self.icon_pos = pos;
                    self.icon = IconState::Carried;
                    self.carry = Carry::Icon;
                }
            }
            Ev::ReturnIcon => {
                if matches!(self.icon, IconState::Carried) {
                    self.icon = IconState::Returning { k: 0.0, from: self.icon_pos };
                }
                self.carry = Carry::Nothing;
            }
        }
    }

    fn target_pose(&self) -> Pose {
        let mut p = Pose::stand();
        let au = if self.act_secs > 0.0 { (self.act_t / self.act_secs).clamp(0.0, 1.0) } else { 0.0 };
        match self.act {
            Act::Idle => {}
            Act::Sit | Act::Sleep => {
                p.pelvis_h = 0.04;
                p.lean = -0.12;
                p.foot_l = vec2(0.20, 0.0);
                p.foot_r = vec2(0.28, 0.0);
                p.hand_l = vec2(-0.12, 0.23);
                p.hand_r = vec2(-0.05, 0.24);
                p.mouth = 0.4;
                if self.act == Act::Sleep {
                    p.lean = 0.20;
                    p.head_tilt = 0.32;
                    p.mouth = 0.0;
                    p.open = 0.15;
                    p.hand_l = vec2(0.10, 0.20);
                    p.hand_r = vec2(0.14, 0.18);
                }
            }
            Act::Wave => {
                p.hand_r = vec2(0.10, -0.20);
                p.head_tilt = 0.08;
                p.mouth = 0.9;
            }
            Act::Dance => {
                p.mouth = 1.0;
                p.open = 0.5;
            }
            Act::Stretch => {
                p.hand_l = vec2(-0.05, -0.27);
                p.hand_r = vec2(0.05, -0.27);
                p.lean = -0.10;
                p.head_tilt = -0.12;
                p.open = 1.0;
                p.mouth = 0.0;
                p.pelvis_h = 0.345;
            }
            Act::Look => {
                p.hand_l = vec2(-0.04, 0.25);
                p.hand_r = vec2(-0.04, 0.25);
                p.mouth = 0.1;
                p.open = 0.25;
            }
            Act::Push => {
                p.lean = 0.30;
                p.pelvis_h = 0.31;
                p.hand_l = vec2(0.25, 0.03);
                p.hand_r = vec2(0.25, 0.0);
                p.foot_l = vec2(-0.12, 0.0);
                p.foot_r = vec2(0.10, 0.0);
                p.mouth = -0.3;
                p.open = 0.4;
            }
            Act::Peek => {
                p.lean = 0.25;
                p.head_tilt = 0.15;
                p.pelvis_h = 0.32;
                p.hand_r = vec2(-0.07, -0.15);
                p.hand_l = vec2(0.10, 0.18);
                p.open = 1.0;
                p.mouth = 0.0;
            }
            Act::Bend => {
                let c = (PI * au).sin().max(0.0).powf(0.7);
                p.pelvis_h = 0.335 - 0.17 * c;
                p.lean = 0.70 * c;
                p.head_tilt = -0.20 * c;
                p.hand_l = vec2(0.10, 0.28);
                p.hand_r = vec2(0.16, 0.28);
                p.foot_l = vec2(-0.05, 0.0);
                p.foot_r = vec2(0.07, 0.0);
                p.mouth = 0.3;
            }
            Act::Place => {
                let c = (PI * au).sin().max(0.0);
                p.lean = 0.12 * c;
                p.hand_l = vec2(0.14, 0.06);
                p.hand_r = vec2(0.14, 0.06);
                p.mouth = 0.5;
            }
            Act::Cheer => {
                p.hand_l = vec2(-0.12, -0.22);
                p.hand_r = vec2(0.12, -0.22);
                p.mouth = 1.0;
                p.open = 0.6;
            }
            Act::Snicker => {
                p.hand_l = vec2(0.07, 0.12);
                p.hand_r = vec2(-0.07, 0.12);
                p.mouth = 1.0;
                p.head_tilt = 0.10;
                p.lean = 0.08;
            }
            Act::Hop => {
                p.hand_l = vec2(-0.12, -0.10);
                p.hand_r = vec2(0.12, -0.10);
                p.mouth = 1.0;
                p.open = 0.3;
            }
        }

        if self.jump_wind > 0.0 {
            p.pelvis_h = 0.23;
            p.lean = 0.14;
            p.hand_l = vec2(-0.12, 0.22);
            p.hand_r = vec2(-0.04, 0.22);
            p.foot_l = vec2(-0.05, 0.0);
            p.foot_r = vec2(0.07, 0.0);
        } else if let Some(j) = self.jump {
            let u = (j.t / j.dur).clamp(0.0, 1.0);
            if u < 0.5 {
                p.hand_l = vec2(-0.10, -0.24);
                p.hand_r = vec2(0.10, -0.24);
                p.foot_l = vec2(-0.02, 0.10);
                p.foot_r = vec2(0.05, 0.13);
                p.mouth = 0.8;
                p.open = 0.3;
            } else {
                p.hand_l = vec2(-0.16, -0.06);
                p.hand_r = vec2(0.16, -0.06);
                p.foot_l = vec2(-0.04, 0.03);
                p.foot_r = vec2(0.04, 0.03);
            }
        }
        if self.land > 0.0 {
            let k = self.land / 0.2;
            p.pelvis_h -= 0.07 * k;
            p.lean += 0.08 * k;
        }

        if self.act == Act::Idle {
            match self.carry {
                Carry::Letter => {
                    p.hand_l = vec2(-0.035, 0.10);
                    p.hand_r = vec2(0.035, 0.10);
                    p.lean -= 0.05;
                }
                Carry::Icon => {
                    p.hand_r = vec2(0.12, -0.22);
                    p.mouth = 0.8;
                }
                Carry::Nothing => {}
            }
        }
        p
    }

    fn overlays(&self, f: &mut Pose, t: f32) {
        let a = self.act_t;
        let fade = if self.act == Act::Idle {
            0.0
        } else {
            (a / 0.25).min((self.act_secs - a) / 0.25).clamp(0.0, 1.0)
        };
        match self.act {
            Act::Wave => {
                f.hand_r.x += (a * 10.0).sin() * 0.06 * fade;
                f.hand_r.y += (a * 10.0).cos() * 0.012 * fade;
            }
            Act::Dance => {
                let s = (a * 7.0).sin();
                f.pelvis_h += s.abs() * 0.03 * fade;
                f.lean += (a * 3.5).sin() * 0.10 * fade;
                f.head_tilt -= (a * 3.5).sin() * 0.08 * fade;
                f.hand_l = lerp2(f.hand_l, vec2(-0.10, -0.14 + 0.13 * s), fade);
                f.hand_r = lerp2(f.hand_r, vec2(0.10, -0.14 - 0.13 * s), fade);
                f.foot_l.y += s.max(0.0) * 0.05 * fade;
                f.foot_r.y += (-s).max(0.0) * 0.05 * fade;
            }
            Act::Sit | Act::Sleep => {
                f.foot_l.y += (0.5 + 0.5 * (t * 3.0).sin()) * 0.025 * fade;
                f.foot_r.y += (0.5 + 0.5 * (t * 3.0 + 1.7).sin()) * 0.025 * fade;
                if self.act == Act::Sleep {
                    f.lean += (t * 1.5).sin() * 0.015 * fade;
                }
            }
            Act::Stretch => {
                f.lean += (a * 2.0).sin() * 0.03 * fade;
                f.hand_l.x += (a * 14.0).sin() * 0.008 * fade;
                f.hand_r.x -= (a * 14.0).sin() * 0.008 * fade;
            }
            Act::Look => {
                f.head_tilt += (a * 1.6).sin() * 0.15 * fade;
            }
            Act::Push => {
                let s = 0.5 + 0.5 * (a * 14.0).sin();
                f.hand_l.x += s * 0.04 * fade;
                f.hand_r.x += s * 0.04 * fade;
                f.lean += s * 0.05 * fade;
            }
            Act::Peek => {
                f.head_tilt += (a * 9.0).sin() * 0.05 * fade;
            }
            Act::Cheer | Act::Hop => {
                let s = (a * 8.0).sin().abs();
                f.pelvis_h += s * 0.045 * fade;
                f.foot_l.y += s * 0.06 * fade;
                f.foot_r.y += s * 0.06 * fade;
                f.hand_l.y += (a * 16.0).sin() * 0.02 * fade;
                f.hand_r.y += (a * 16.0).cos() * 0.02 * fade;
            }
            Act::Snicker => {
                f.lean += (a * 18.0).sin() * 0.05 * fade;
                f.hand_l.x += (a * 14.0).sin() * 0.02 * fade;
                f.hand_r.x -= (a * 14.0).sin() * 0.02 * fade;
            }
            Act::Bend | Act::Place | Act::Idle => {}
        }

        let w = self.walk_w;
        let gp = gait_p(self.eff_gait());
        let ph = self.phase;
        let (lx, ly) = gait_foot(ph / TAU, gp.a, gp.lf);
        let (rx, ry) = gait_foot(ph / TAU + 0.5, gp.a, gp.lf);
        f.foot_l.x += lx * w;
        f.foot_l.y += ly * w;
        f.foot_r.x += rx * w;
        f.foot_r.y += ry * w;
        f.pelvis_h += (-(2.0 * ph).cos() * 0.012 - 0.008 - gp.crouch + gp.bounce * ph.sin().abs()) * w;
        f.lean += (gp.lean + (2.0 * ph - 0.5).sin() * 0.014) * w;
        f.head_tilt += ((2.0 * ph - 1.0).sin() * 0.018 - gp.lean * 0.4) * w;
        let free_l = self.act == Act::Idle && self.carry != Carry::Letter;
        let free_r = self.act == Act::Idle && self.carry == Carry::Nothing;
        if free_l {
            f.hand_l.x += (ph - 0.35).cos() * gp.arm * w;
            f.hand_l.y -= (0.5 + 0.5 * (ph - 0.35).cos()).powi(2) * (0.02 + gp.arm * 0.25) * w;
            if self.eff_gait() == Gait::Run {
                f.hand_l.y -= 0.07 * w;
            }
            if self.eff_gait() == Gait::Sneak {
                f.hand_l = lerp2(f.hand_l, vec2(0.02, 0.14), w);
            }
        }
        if free_r {
            f.hand_r.x -= (ph - 0.35).cos() * gp.arm * w;
            f.hand_r.y -= (0.5 + 0.5 * (ph + PI - 0.35).cos()).powi(2) * (0.02 + gp.arm * 0.25) * w;
            if self.eff_gait() == Gait::Run {
                f.hand_r.y -= 0.07 * w;
            }
            if self.eff_gait() == Gait::Sneak {
                f.hand_r = lerp2(f.hand_r, vec2(-0.02, 0.14), w);
            }
        }

        let idle = 1.0 - w;
        f.pelvis_h += (t * 2.2).sin() * 0.004 * idle;
        f.lean += ((t * 1.1).sin() * 0.01 + (t * 0.45).sin() * 0.012) * idle;
        f.head_tilt += ((t * 0.5).sin() * 0.02 + (t * 1.3 + 1.0).sin() * 0.008) * idle;
        f.hand_l.x += (t * 1.3).sin() * 0.006 * idle;
        f.hand_r.x -= (t * 1.1 + 0.8).sin() * 0.006 * idle;
    }

    fn animate(&mut self, dt: f32, t: f32) {
        let walk_goal = if self.moving { 1.0 } else { 0.0 };
        self.walk_w += (walk_goal - self.walk_w) * (1.0 - (-12.0 * dt).exp());
        self.face_s += (self.face - self.face_s) * (1.0 - (-16.0 * dt).exp());

        let tgt = self.target_pose();
        let k = 1.0 - (-14.0 * dt).exp();
        self.pose.approach(&tgt, k);
        let mut fin = self.pose;
        self.overlays(&mut fin, t);
        fin.head_tilt += self.look.x * 0.05;

        self.next_blink -= dt;
        if self.next_blink <= 0.0 {
            self.blink = 0.14;
            self.next_blink = 2.0 + self.rand01() * 3.5;
        }
        self.blink = (self.blink - dt).max(0.0);
        let mut eo: f32 = if self.blink > 0.0 { 0.1 } else { 1.0 };
        match self.act {
            Act::Sleep => eo = 0.06,
            Act::Stretch => eo = eo.min(0.25),
            Act::Peek | Act::Cheer => {
                if eo > 0.5 {
                    eo = 1.25;
                }
            }
            _ => {}
        }
        self.eye_open += (eo - self.eye_open) * (1.0 - (-30.0 * dt).exp());

        let mut lt = egui::Vec2::ZERO;
        if let Some(c) = self.cursor {
            let d = c - self.skel.head_c;
            if d.length() < 700.0 {
                lt = vec2((d.x / 140.0).clamp(-1.0, 1.0), (d.y / 140.0).clamp(-1.0, 1.0));
            }
        }
        match self.act {
            Act::Look => lt = vec2((self.act_t * 1.6).sin(), 0.0),
            Act::Snicker => lt = vec2((self.act_t * 7.0).sin(), 0.0),
            Act::Peek => lt = vec2(0.0, 1.0),
            Act::Sleep => lt = egui::Vec2::ZERO,
            _ => {}
        }
        if self.carry == Carry::Icon && self.act == Act::Idle {
            lt = vec2((t * 4.0).sin(), 0.0);
        }
        self.look += (lt - self.look) * (1.0 - (-12.0 * dt).exp());

        self.fin = fin;
        self.skel = compute_skel(self.pos, &fin, self.face_s);
    }

    fn update_icon(&mut self, dt: f32) {
        let mut done = false;
        match &mut self.icon {
            IconState::Returning { k, .. } => {
                *k += dt / 0.3;
                done = *k >= 1.0;
            }
            IconState::Carried => {
                let target = self.skel.hand_r + vec2(0.0, -0.13 * MASCOT_H);
                self.icon_pos += (target - self.icon_pos) * (1.0 - (-18.0 * dt).exp());
            }
            _ => {}
        }
        if done {
            self.icon = IconState::Home;
        }
    }

    fn update_letter(&mut self, dt: f32, g: &Geo) {
        let carry_target = self.skel.chest;
        let mut finished = false;
        if let Some(l) = &mut self.letter {
            let goal = if l.state == LState::Carried { CARRY_SCALE } else { 1.0 };
            l.scale += (goal - l.scale) * (1.0 - (-14.0 * dt).exp());
            match l.state {
                LState::Falling => {
                    l.vel.y += GRAVITY * dt;
                    l.center += l.vel * dt;
                    l.rot += l.rot_vel * dt;
                    let r = l.rot.cos().abs() * CAP_H * 0.5 + l.rot.sin().abs() * l.w * 0.5;
                    if l.center.y + r >= FLOOR_Y {
                        l.center.y = FLOOR_Y - r;
                        if l.vel.y > 160.0 {
                            l.vel.y = -l.vel.y * 0.38;
                            l.vel.x *= 0.65;
                            l.rot_vel *= 0.55;
                        } else {
                            l.state = LState::Resting;
                            l.vel = egui::Vec2::ZERO;
                            l.rot_vel = 0.0;
                            l.rot = (l.rot + PI).rem_euclid(TAU) - PI;
                            l.target_rot = (l.rot / FRAC_PI_2).round() * FRAC_PI_2;
                        }
                    }
                }
                LState::Resting => {
                    l.rot += (l.target_rot - l.rot) * (1.0 - (-12.0 * dt).exp());
                    let r = l.rot.cos().abs() * CAP_H * 0.5 + l.rot.sin().abs() * l.w * 0.5;
                    l.center.y = FLOOR_Y - r;
                }
                LState::Carried => {
                    l.center += (carry_target - l.center) * (1.0 - (-16.0 * dt).exp());
                    l.rot += (0.0 - l.rot) * (1.0 - (-10.0 * dt).exp());
                }
                LState::Returning => {
                    l.ret_t += dt / 0.4;
                    let u = ease_out(l.ret_t);
                    let to = g.slot_center(l.idx);
                    l.center = Pos2::new(
                        l.ret_from.x + (to.x - l.ret_from.x) * u,
                        l.ret_from.y + (to.y - l.ret_from.y) * u,
                    );
                    l.rot = l.ret_rot * (1.0 - u);
                    if l.ret_t >= 1.0 {
                        finished = true;
                    }
                }
            }
        }
        if finished {
            self.letter = None;
        }
    }

    fn paint(&self, painter: &Painter, o: Pos2, t: f32, g: &Geo, icons: &Icons, vendors: &[Vendor], spr: &Sprites) {
        let appear = ease_out((t - 1.2) / 0.8);
        if appear <= 0.0 {
            return;
        }
        let scr = |p: Pos2| o + p.to_vec2();
        let u = MASCOT_H;
        let s = &self.skel;
        let ink = INK.gamma_multiply(appear);
        let tint = Color32::WHITE.gamma_multiply(appear);

        match self.icon {
            IconState::Placed { pos, rot } => {
                let drop = ((0.25 - (t - self.placed_at)) / 0.25).clamp(0.0, 1.0);
                let c = Pos2::new(pos.x, pos.y - drop * 40.0);
                draw_icon_group(painter, icons, vendors, scr(c), 28.0, rot + 0.06 * (t * 2.0).sin(), 1.0);
            }
            IconState::Returning { k, from } => {
                let to = g.icon_center().unwrap_or(from);
                let e = ease_out(k);
                let c = Pos2::new(from.x + (to.x - from.x) * e, from.y + (to.y - from.y) * e);
                draw_icon_group(painter, icons, vendors, scr(c), 26.0 - 8.0 * e, 0.0, 1.0);
            }
            _ => {}
        }

        if self.jump.is_none() || self.jump_wind > 0.0 {
            painter.add(Shape::ellipse_filled(
                scr(self.pos) + vec2(0.0, 1.0),
                vec2(0.17 * u, 0.035 * u),
                Color32::from_black_alpha((90.0 * appear) as u8),
            ));
        }

        let flip = s.face < 0.0;
        let fa = s.face.abs();

        for (hip, knee, foot) in [(s.hip_l, s.knee_l, s.foot_l), (s.hip_r, s.knee_r, s.foot_r)].iter().copied() {
            draw_limb(painter, &spr.leg, scr(hip), scr(knee), scr(foot), 0.0, 0.012 * u, false, tint);
        }
        for foot in [s.foot_l, s.foot_r].iter().copied() {
            draw_sprite(painter, &spr.foot, scr(foot), vec2(0.28, 0.28), 0.0, 1.0, flip, tint);
        }
        draw_sprite(painter, &spr.torso, scr(s.torso_base), vec2(0.5, 1.0), s.torso_ang, 0.5 + 0.5 * fa, false, tint);
        draw_sprite(painter, &spr.head, scr(s.neck), vec2(0.5, 1.0), s.head_ang, 1.0, false, tint);

        let hc = scr(s.head_c);
        let hr = s.head_rot;
        let f = s.face;
        let eye_x = [-0.033 + 0.033 * f, 0.033 + 0.037 * f];
        let eye_w = [1.0 - 0.3 * (-f).max(0.0), 1.0 - 0.3 * f.max(0.0)];
        for k in 0..2 {
            let c = hc + hr * vec2(eye_x[k] * u + self.look.x * 0.012 * u, -0.007 * u + self.look.y * 0.010 * u);
            let rx = 0.026 * u * eye_w[k];
            let ry = 0.037 * u * self.eye_open.clamp(0.08, 1.0);
            painter.add(Shape::ellipse_filled(c, vec2(rx, ry), ink));
            painter.add(Shape::ellipse_stroke(
                c,
                vec2(rx + 0.007 * u, ry + 0.007 * u),
                Stroke::new(0.8_f32, INK.gamma_multiply(0.55 * appear)),
            ));
        }
        let m = hc + hr * vec2(0.02 * u * f, 0.072 * u);
        let w = 0.022 * u;
        painter.add(Shape::line_segment(
            [m + hr * vec2(-w, 0.0), m + hr * vec2(w, 0.0)],
            Stroke::new(1.1_f32, INK.gamma_multiply(0.6 * appear)),
        ));

        if let Some(l) = &self.letter {
            draw_letter(painter, l.ch, TITLE_SIZE * l.scale, scr(l.center), l.rot, Color32::WHITE);
        }

        for (k, &(sh, el, hd)) in [(s.sh_l, s.el_l, s.hand_l), (s.sh_r, s.el_r, s.hand_r)].iter().enumerate() {
            draw_limb(painter, &spr.arm, scr(sh), scr(el), scr(hd), 0.022 * u, 0.036 * u, k == 1, tint);
        }

        if self.icon_carried() {
            draw_icon_group(painter, icons, vendors, scr(self.icon_pos), 26.0, 0.12 * (t * 6.0).sin(), 1.0);
        }

        let top = scr(s.head_c) + vec2(0.0, -0.18 * u);
        match self.act {
            Act::Sleep => {
                for i in 0..3 {
                    let ph = (t * 0.6 + i as f32 / 3.0) % 1.0;
                    let p = top + vec2(14.0 + ph * 16.0, -ph * 38.0);
                    painter.text(
                        p,
                        Align2::CENTER_CENTER,
                        "z",
                        FontId::proportional(10.0 + ph * 9.0),
                        Color32::WHITE.gamma_multiply((1.0 - ph) * appear),
                    );
                }
            }
            Act::Peek => {
                painter.text(top + vec2(0.0, -8.0), Align2::CENTER_CENTER, "!", FontId::proportional(24.0), Color32::WHITE.gamma_multiply(appear));
            }
            Act::Look => {
                painter.text(top + vec2(0.0, -8.0), Align2::CENTER_CENTER, "?", FontId::proportional(22.0), Color32::WHITE.gamma_multiply(appear));
            }
            _ => {}
        }
    }

    fn icon_carried(&self) -> bool {
        matches!(self.icon, IconState::Carried)
    }
}

struct LoadedAssets {
    banner_dark: Option<ColorImage>,
    banner_light: Option<ColorImage>,
    logo: Option<(ColorImage, bool)>,
}

fn decode_scaled(bytes: &[u8], max_side: u32) -> Option<image::RgbaImage> {
    use image::imageops::{self, FilterType};
    let img = image::load_from_memory(bytes).ok()?.into_rgba8();
    let (w, h) = img.dimensions();
    if w == 0 || h == 0 {
        return None;
    }
    let big = w.max(h);
    if big <= max_side {
        return Some(img);
    }
    let k = max_side as f32 / big as f32;
    let nw = ((w as f32 * k).round() as u32).max(1);
    let nh = ((h as f32 * k).round() as u32).max(1);
    Some(imageops::resize(&img, nw, nh, FilterType::Triangle))
}

fn to_color_image(img: &image::RgbaImage) -> ColorImage {
    let (w, h) = img.dimensions();
    ColorImage::from_rgba_unmultiplied([w as usize, h as usize], img.as_raw())
}

fn decode_banner(bytes: &[u8]) -> Option<ColorImage> {
    decode_scaled(bytes, 1920).map(|i| to_color_image(&i))
}

fn decode_logo(bytes: &[u8]) -> Option<(ColorImage, bool)> {
    let img = decode_scaled(bytes, 256)?;
    let (mut sum, mut n) = (0.0_f64, 0.0_f64);
    for px in img.pixels() {
        if px.0[3] > 128 {
            sum += 0.299 * px.0[0] as f64 + 0.587 * px.0[1] as f64 + 0.114 * px.0[2] as f64;
            n += 1.0;
        }
    }
    let dark = n > 0.0 && (sum / n) < 128.0;
    Some((to_color_image(&img), dark))
}

fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

fn reveal(age: f32, delay: f32) -> (f32, f32) {
    let e = ease_out((age - delay) / 0.6);
    (e, (1.0 - e) * 18.0)
}

fn hover_anim(ctx: &egui::Context, id: egui::Id, on: bool) -> f32 {
    ctx.animate_bool_with_time(id, on, 0.14)
}

fn gradient_rect(painter: &Painter, rect: Rect, tl: Color32, tr: Color32, br: Color32, bl: Color32) {
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), tl);
    mesh.colored_vertex(rect.right_top(), tr);
    mesh.colored_vertex(rect.right_bottom(), br);
    mesh.colored_vertex(rect.left_bottom(), bl);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(Shape::mesh(mesh));
}

#[allow(dead_code)]
fn faux_bold(painter: &Painter, pos: Pos2, text: &str, size: f32, color: Color32) {
    let font = FontId::proportional(size);
    let shadow = Color32::from_black_alpha((color.a() as f32 * 0.5) as u8);
    painter.text(pos + vec2(0.0, 4.0), Align2::LEFT_TOP, text, font.clone(), shadow);
    painter.text(pos + vec2(1.0, 4.0), Align2::LEFT_TOP, text, font.clone(), shadow);
    for dx in [0.0_f32, 1.0, 2.0] {
        painter.text(pos + vec2(dx, 0.0), Align2::LEFT_TOP, text, font.clone(), color);
    }
}

fn text_block(
    painter: &Painter,
    pos: Pos2,
    text: &str,
    size: f32,
    color: Color32,
    max_w: f32,
    max_rows: usize,
) -> f32 {
    let mut job = LayoutJob::single_section(
        text.to_string(),
        TextFormat {
            font_id: FontId::proportional(size),
            color,
            ..Default::default()
        },
    );
    job.wrap.max_width = max_w;
    job.wrap.max_rows = max_rows;
    job.wrap.overflow_character = Some('…');
    let galley = painter.layout_job(job);
    let h = galley.size().y;
    painter.galley(pos, galley, color);
    h
}

struct Particle {
    x: f32,
    y: f32,
    speed: f32,
    size: f32,
    phase: f32,
    sway: f32,
}

fn make_particles() -> Vec<Particle> {
    let mut seed: u32 = 0x1234_5678;
    let mut rnd = move || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 8) as f32 / 16_777_216.0
    };
    (0..26)
        .map(|_| Particle {
            x: rnd(),
            y: rnd(),
            speed: 0.012 + rnd() * 0.03,
            size: 1.2 + rnd() * 2.4,
            phase: rnd() * 6.28,
            sway: 0.004 + rnd() * 0.012,
        })
        .collect()
}

fn draw_particles(painter: &Painter, rect: Rect, ps: &[Particle], t: f32, tint: Color32, fade: f32) {
    for p in ps {
        let y = (p.y - p.speed * t).rem_euclid(1.0);
        let x = p.x + (t * 0.4 + p.phase).sin() * p.sway;
        let twinkle = 0.5 + 0.5 * (t * 1.3 + p.phase * 3.0).sin();
        let edge = (y * (1.0 - y) * 4.0).clamp(0.0, 1.0);
        let a = (0.10 + 0.35 * twinkle) * edge * fade;
        let c = Pos2::new(rect.left() + x * rect.width(), rect.top() + y * rect.height());
        painter.circle_filled(c, p.size * 3.0, tint.gamma_multiply(a * 0.18));
        painter.circle_filled(c, p.size, tint.gamma_multiply(a));
    }
}

fn play_button_hero(
    ui: &egui::Ui,
    p: &Palette,
    rect: Rect,
    label: &str,
    enabled: bool,
    a: f32,
    t: f32,
) -> bool {
    let id = ui.id().with("play_btn");
    let resp = ui.interact(rect, id, egui::Sense::click());
    let hov = if enabled { hover_anim(ui.ctx(), id.with("h"), resp.hovered()) } else { 0.0 };
    let painter = ui.painter().clone();
    let r = rect.expand(hov * 1.5);
    let round = Rounding::same(9.0);

    if enabled {
        let pulse = 0.5 + 0.5 * (t * 2.2).sin();
        let g = 4.0 + 3.0 * pulse + hov * 4.0;
        painter.rect_filled(
            r.expand(g),
            Rounding::same(9.0 + g),
            p.accent.gamma_multiply((0.14 + 0.10 * pulse + 0.12 * hov) * a),
        );
    }
    let fill = if enabled {
        p.accent.lerp_to_gamma(p.accent_hover, hov)
    } else {
        Color32::from_rgb(40, 40, 40)
    };
    painter.rect_filled(r, round, fill.gamma_multiply(a));
    if enabled {
        let top = Rect::from_min_max(r.min, Pos2::new(r.max.x, r.center().y));
        painter.rect_filled(
            top,
            Rounding { nw: 9.0, ne: 9.0, sw: 0.0, se: 0.0 },
            Color32::from_white_alpha((18.0 * a) as u8),
        );
    }
    let cy = r.center().y;
    let ic = Pos2::new(r.left() + 26.0, cy);
    let ink = if enabled { p.on_accent.gamma_multiply(a) } else { Color32::WHITE.gamma_multiply(a * 0.5) };
    painter.circle_filled(ic, 11.0, ink);
    painter.add(Shape::convex_polygon(
        vec![ic + vec2(-3.5, -5.5), ic + vec2(-3.5, 5.5), ic + vec2(6.0, 0.0)],
        if enabled { p.accent.gamma_multiply(a) } else { fill.gamma_multiply(a) },
        Stroke::NONE,
    ));
    painter.text(
        Pos2::new(r.left() + 48.0, cy),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(16.5),
        ink,
    );
    if enabled && resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    enabled && resp.clicked()
}

fn glass_button(
    ui: &egui::Ui,
    rect: Rect,
    salt: &str,
    label: &str,
    size: f32,
    color: Color32,
    a: f32,
) -> bool {
    let id = ui.id().with(salt);
    let resp = ui.interact(rect, id, egui::Sense::click());
    let h = hover_anim(ui.ctx(), id.with("h"), resp.hovered());
    let painter = ui.painter();
    let r = rect.expand(h);
    painter.rect_filled(r, Rounding::same(9.0), Color32::from_black_alpha(((110.0 + 60.0 * h) * a) as u8));
    painter.rect_stroke(
        r,
        Rounding::same(9.0),
        Stroke::new(1.0_f32, Color32::from_white_alpha(((26.0 + 50.0 * h) * a) as u8)),
    );
    painter.text(r.center(), Align2::CENTER_CENTER, label, FontId::proportional(size), color.gamma_multiply(a));
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
}

fn glass_card(painter: &Painter, rect: Rect, hover: f32, a: f32, accent: Color32) {
    painter.rect_filled(rect, Rounding::same(12.0), Color32::from_black_alpha((196.0 * a) as u8));
    let edge = Color32::from_white_alpha(24).lerp_to_gamma(accent, hover);
    painter.rect_stroke(rect, Rounding::same(12.0), Stroke::new(1.0_f32, edge.gamma_multiply(a)));
}

fn section_label(painter: &Painter, pos: Pos2, text: &str, a: f32) {
    painter.text(
        pos,
        Align2::LEFT_TOP,
        text,
        FontId::proportional(11.5),
        Color32::from_white_alpha((235.0 * a) as u8),
    );
}

#[derive(Clone, Copy, PartialEq)]
enum ExeState {
    Unset,
    Missing,
    Ready,
}

#[derive(Default)]
struct Actions {
    launch: bool,
    stop: bool,
    toggle_settings: bool,
    retry_news: bool,
    open_url: Option<String>,
}

struct App {
    cfg: Config,
    ports: Vec<PortEntry>,
    icons: Icons,
    child: Option<Child>,
    status: String,
    status_ok: bool,
    sys: Option<SysInfo>,
    sys_rx: Option<Receiver<SysInfo>>,

    t0: Instant,
    particles: Vec<Particle>,
    assets_rx: Option<Receiver<LoadedAssets>>,
    banner_dark: Option<TextureHandle>,
    banner_light: Option<TextureHandle>,
    banner_at: f32,
    mascot: Mascot,
    sprites: Sprites,
    repo_rx: Option<Receiver<RepoMsg>>,
    repo_msg: String,
    repo_launch_after: bool,
    check_rx: Option<Receiver<Option<String>>>,
    cnf_check_rx: Option<Receiver<Option<String>>>,
    hash_rx: Option<Receiver<Result<String, String>>>,
    pending: Option<(PathBuf, PathBuf, PathBuf)>,
    update_prompt: Option<String>,
    error_dialog: Option<(String, String)>,
    ver_rx: Option<Receiver<Option<(String, String)>>>,
    ver_msg: String,
    ver_manual: bool,
    launcher_update: Option<(String, String)>,
    round_tries: u32,
    title_slots: Vec<(char, f32, f32)>,
    title_row_h: f32,
    combo_icon: Option<Pos2>,
    sel_vendors: &'static [Vendor],
    logo: Option<TextureHandle>,
    logo_dark: bool,
    show_settings: bool,

    news: NewsState,
    news_rx: Option<Receiver<Result<NewsItem, String>>>,
    news_fetched_at: Instant,

    exe_state: ExeState,
    exe_checked: Instant,
}

impl App {
    fn new(ctx: egui::Context) -> Self {
        let mut fonts = egui::FontDefinitions::default();
        fonts
            .font_data
            .insert("title".to_owned(), egui::FontData::from_static(TITLE_TTF).into());
        fonts
            .families
            .insert(egui::FontFamily::Name("title".into()), vec!["title".to_owned()]);
        ctx.set_fonts(fonts);

        let icons = Icons::load(&ctx);
        let sprites = Sprites::load(&ctx).expect("mascot sprites");

        let (tx, rx) = channel();
        {
            let c = ctx.clone();
            thread::spawn(move || {
                let _ = tx.send(detect_sysinfo());
                c.request_repaint();
            });
        }

        let (atx, arx) = channel();
        {
            let c = ctx.clone();
            thread::spawn(move || {
                let banner_dark = decode_banner(BANNER_DARK_JPG);
                let banner_light = decode_banner(BANNER_LIGHT_JPG);
                let logo = decode_logo(LOGO_PNG);
                let _ = atx.send(LoadedAssets { banner_dark, banner_light, logo });
                c.request_repaint();
            });
        }

        let mut app = Self {
            cfg: load_config(),
            ports: default_ports(),
            icons,
            child: None,
            status: "Ready".into(),
            status_ok: true,
            sys: None,
            sys_rx: Some(rx),
            t0: Instant::now(),
            particles: make_particles(),
            assets_rx: Some(arx),
            banner_dark: None,
            banner_light: None,
            banner_at: 0.0,
            mascot: Mascot::new(),
            sprites,
            repo_rx: None,
            repo_msg: String::new(),
            repo_launch_after: false,
            check_rx: None,
            cnf_check_rx: None,
            hash_rx: None,
            pending: None,
            update_prompt: None,
            error_dialog: None,
            ver_rx: None,
            ver_msg: String::new(),
            ver_manual: false,
            launcher_update: None,
            round_tries: 0,
            title_slots: Vec::new(),
            title_row_h: 0.0,
            combo_icon: None,
            sel_vendors: &[],
            logo: None,
            logo_dark: false,
            show_settings: false,
            news: NewsState::Loading,
            news_rx: None,
            news_fetched_at: Instant::now(),
            exe_state: ExeState::Unset,
            exe_checked: Instant::now() - Duration::from_secs(10),
        };
        app.start_news_fetch(&ctx);
        app.start_version_check(&ctx, false);
        app
    }

    fn start_news_fetch(&mut self, ctx: &egui::Context) {
        let (tx, rx) = channel();
        let c = ctx.clone();
        thread::spawn(move || {
            let _ = tx.send(fetch_latest_news());
            c.request_repaint();
        });
        self.news_rx = Some(rx);
        self.news_fetched_at = Instant::now();
        if !matches!(self.news, NewsState::Ready(_)) {
            self.news = NewsState::Loading;
        }
    }

    fn is_running(&mut self) -> bool {
        match &mut self.child {
            Some(c) => match c.try_wait() {
                Ok(None) => true,
                _ => {
                    self.child = None;
                    self.status = "Game closed".into();
                    self.status_ok = true;
                    false
                }
            },
            None => false,
        }
    }

    fn active_exe(&self) -> &str {
        self.cfg.port_exes
            .get(self.cfg.selected_port)
            .map(|s| s.as_str())
            .unwrap_or("")
    }

    /// CNF/larp: the game folder the user picked, if it holds game_scarlett_master.exe.
    fn cnf_game_dir(&self) -> Option<PathBuf> {
        let raw = self.cfg.port_dirs.get(self.cfg.selected_port)?;
        if raw.trim().is_empty() {
            return None;
        }
        let dir = resolve_path(raw);
        if dir.join("game_scarlett_master.exe").is_file() { Some(dir) } else { None }
    }

    fn compute_exe_state(&self) -> ExeState {
        if self.is_cnf_selected() {
            let raw = self.cfg.port_dirs.get(self.cfg.selected_port).map(|s| s.as_str()).unwrap_or("");
            return if raw.trim().is_empty() {
                ExeState::Unset
            } else if self.cnf_game_dir().is_some() {
                ExeState::Ready
            } else {
                ExeState::Missing
            };
        }
        let raw = self.active_exe();
        if raw.trim().is_empty() {
            ExeState::Unset
        } else if resolve_path(raw).is_file() {
            ExeState::Ready
        } else {
            ExeState::Missing
        }
    }

    fn build_args(&self) -> Vec<String> {
        let mut args = vec![match self.cfg.mode {
            Mode::Fullscreen => "-fullscreen".to_string(),
            Mode::Borderless => "-borderless".to_string(),
            Mode::Windowed => "-windowed".to_string(),
        }];
        args.push(format!("-width={}", self.cfg.width));
        args.push(format!("-height={}", self.cfg.height));
        args.extend(self.cfg.extra_args.split_whitespace().map(String::from));
        args
    }

    fn active_repo(&self) -> &str {
        self.cfg
            .port_repos
            .get(self.cfg.selected_port)
            .map(|s| s.as_str())
            .unwrap_or("")
    }

    fn is_cnf_selected(&self) -> bool {
        self.ports.get(self.cfg.selected_port).map_or(false, |e| e.cnf)
    }

    fn cnf_repo_url(&self) -> String {
        let u = self.active_repo().trim();
        if u.is_empty() { CNF_REPO.to_string() } else { u.to_string() }
    }

    /// GPU vendor whose CNF build is used: the manual choice, else the detected GPU
    /// (a dedicated NVIDIA card wins over an AMD iGPU on laptops).
    fn cnf_vendor(&self) -> Vendor {
        match self.cfg.cnf_vendor {
            1 => Vendor::Nvidia,
            2 => Vendor::Amd,
            _ => match &self.sys {
                Some(info) => {
                    if info.gpus.iter().any(|g| gpu_is(&g.name, Vendor::Nvidia)) {
                        Vendor::Nvidia
                    } else if info.gpus.iter().any(|g| gpu_is(&g.name, Vendor::Amd)) {
                        Vendor::Amd
                    } else {
                        Vendor::Nvidia
                    }
                }
                None => Vendor::Nvidia,
            },
        }
    }

    fn cnf_vram(&self, v: Vendor) -> Option<u64> {
        self.sys
            .as_ref()?
            .gpus
            .iter()
            .filter(|g| gpu_is(&g.name, v))
            .filter_map(|g| g.vram)
            .max()
    }

    /// series-x.cmd (16 GB+ VRAM) or series-s.cmd (everything else).
    fn cnf_script_name(&self, v: Vendor) -> &'static str {
        match self.cfg.cnf_console {
            1 => "series-x.cmd",
            2 => "series-s.cmd",
            _ => {
                if self.cnf_vram(v).map_or(false, |b| b >= 15 * 1_073_741_824) {
                    "series-x.cmd"
                } else {
                    "series-s.cmd"
                }
            }
        }
    }

    fn launch_cnf(&mut self, ctx: &egui::Context) {
        if self.cnf_game_dir().is_none() {
            self.status = "Select your game folder".into();
            self.status_ok = false;
            self.show_settings = true;
            return;
        }
        let v = self.cnf_vendor();
        if !cnf_installed(v) {
            self.start_repo_download(ctx, true);
            return;
        }
        let url = self.cnf_repo_url();
        let (tx, rx) = channel();
        let c = ctx.clone();
        thread::spawn(move || {
            let _ = tx.send(fetch_cnf_latest(&url, v));
            c.request_repaint();
        });
        self.cnf_check_rx = Some(rx);
        self.status = "Checking for updates…".into();
        self.status_ok = true;
    }

    fn spawn_cnf(&mut self, ctx: &egui::Context) {
        let v = self.cnf_vendor();
        let root = cnf_root(v);
        let Some(game_dir) = self.cnf_game_dir() else {
            self.status = "Select your game folder".into();
            self.status_ok = false;
            self.show_settings = true;
            return;
        };
        let script = root.join(self.cnf_script_name(v));
        if !script.is_file() {
            self.status = "CNF files missing, press Update in settings".into();
            self.status_ok = false;
            self.show_settings = true;
            return;
        }
        // Same thing configure.cmd does: tell larp where the game is.
        if let Err(e) = std::fs::write(root.join("game-dir.txt"), game_dir.to_string_lossy().as_bytes()) {
            self.status = "Cannot write game-dir.txt".into();
            self.status_ok = false;
            self.error_dialog = Some(("Cannot write game-dir.txt".to_string(), e.to_string()));
            return;
        }
        save_config(&self.cfg);

        let mut cmd = Command::new(&script);
        cmd.current_dir(&root);
        cmd.env(
            "LARP_DISPLAY_MODE",
            match self.cfg.mode {
                Mode::Fullscreen => "fullscreen",
                Mode::Borderless => "borderless",
                Mode::Windowed => "windowed",
            },
        );
        // larp only accepts these output sizes cleanly (see its docs/troubleshooting).
        if [(2560, 1440), (1920, 1080), (1664, 936), (1280, 720)]
            .contains(&(self.cfg.width, self.cfg.height))
        {
            cmd.env("LARP_RESOLUTION", format!("{}x{}", self.cfg.width, self.cfg.height));
        }
        hide_window(&mut cmd);
        match cmd.spawn() {
            Ok(child) => {
                self.child = Some(child);
                self.status = "Game running".into();
                self.status_ok = true;
                if self.cfg.close_on_launch {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
            Err(e) => {
                self.status = "Could not start".into();
                self.status_ok = false;
                self.error_dialog = Some(("Could not start CNF/larp".to_string(), e.to_string()));
            }
        }
    }

    /// NVIDIA only, once: raises the driver's shader heap (needs admin, so Windows asks).
    fn run_nv_profile(&mut self) {
        let exe = cnf_root(Vendor::Nvidia).join("bin").join("larp.exe");
        if !exe.is_file() {
            self.status = "Download the NVIDIA build first".into();
            self.status_ok = false;
            return;
        }
        let big = self.cnf_vram(Vendor::Nvidia).map_or(false, |b| b >= 11 * 1_073_741_824);
        let mb = if big { 2048 } else { 1024 };
        let ps = format!(
            "Start-Process -FilePath '{}' -ArgumentList 'nv-profile','--mb','{}' -Verb RunAs",
            exe.display().to_string().replace('\'', "''"),
            mb
        );
        let mut cmd = Command::new("powershell");
        cmd.args(["-NoProfile", "-Command", &ps]);
        hide_window(&mut cmd);
        match cmd.spawn() {
            Ok(_) => {
                self.status = format!("Accept the admin prompt (shader heap {mb} MB)");
                self.status_ok = true;
            }
            Err(_) => {
                self.status = "Could not run nv-profile".into();
                self.status_ok = false;
            }
        }
    }

    fn start_repo_download(&mut self, ctx: &egui::Context, then_launch: bool) {
        if self.repo_rx.is_some() {
            self.status = "Downloading…".into();
            self.status_ok = true;
            return;
        }
        let cnf = self.is_cnf_selected();
        let vendor = self.cnf_vendor();
        let url = if cnf { self.cnf_repo_url() } else { self.active_repo().trim().to_string() };
        if parse_github(&url).is_none() {
            self.repo_msg = "Not a GitHub link (https://github.com/owner/repo)".into();
            self.status = "Bad GitHub link".into();
            self.status_ok = false;
            self.show_settings = true;
            return;
        }
        let (tx, rx) = channel();
        let c = ctx.clone();
        thread::spawn(move || {
            let r = if cnf { download_cnf(&url, vendor, &tx) } else { download_repo(&url, &tx) };
            let _ = tx.send(RepoMsg::Done(r));
            c.request_repaint();
        });
        self.repo_rx = Some(rx);
        self.repo_launch_after = then_launch;
        self.repo_msg = "Starting…".into();
        self.status = "Downloading…".into();
        self.status_ok = true;
    }

    fn poll_repo(&mut self, ctx: &egui::Context) {
        let mut done = None;
        if let Some(rx) = &self.repo_rx {
            while let Ok(m) = rx.try_recv() {
                match m {
                    RepoMsg::Progress(s) => self.repo_msg = s,
                    RepoMsg::Done(r) => done = Some(r),
                }
            }
        }
        let Some(result) = done else { return };
        self.repo_rx = None;
        let launch_after = std::mem::take(&mut self.repo_launch_after);
        match result {
            Ok(root) => {
                if self.is_cnf_selected() && root.join("bin").join("larp.exe").is_file() {
                    self.repo_msg = "Downloaded".into();
                    self.status = "CNF/larp ready".into();
                    self.status_ok = true;
                    if launch_after {
                        self.spawn_cnf(ctx);
                    }
                } else if repo_script(&root).is_some() {
                    self.repo_msg = "Downloaded".into();
                    self.status = "Repository ready".into();
                    self.status_ok = true;
                    if launch_after {
                        self.launch(ctx);
                    }
                } else {
                    self.repo_msg = "Downloaded, but no scripts/play*.ps1 in it".into();
                    self.status = "No play script in the repository".into();
                    self.status_ok = false;
                }
            }
            Err(e) => {
                self.repo_msg = e;
                self.status = "Download failed".into();
                self.status_ok = false;
            }
        }
    }

    fn launch_from_repo(&mut self, ctx: &egui::Context, repo: &str) {
        let Some(root) = repo_root(repo) else {
            self.status = "Bad GitHub link".into();
            self.status_ok = false;
            self.show_settings = true;
            return;
        };
        let script = if root.is_dir() { repo_script(&root) } else { None };
        let Some(script) = script else {
            self.start_repo_download(ctx, true);
            return;
        };
        let raw = self.active_exe().to_string();
        let exe = resolve_path(&raw);
        if raw.trim().is_empty() || !exe.is_file() {
            self.status = "Select game_scarlett_master.exe".into();
            self.status_ok = false;
            self.show_settings = true;
            return;
        }
        let url = repo.to_string();
        let (tx, rx) = channel();
        let c = ctx.clone();
        thread::spawn(move || {
            let _ = tx.send(fetch_remote_sha(&url));
            c.request_repaint();
        });
        self.check_rx = Some(rx);
        self.pending = Some((script, root, exe));
        self.status = "Checking for updates…".into();
        self.status_ok = true;
    }

    fn begin_verify(&mut self, ctx: &egui::Context, script: PathBuf, root: PathBuf, exe: PathBuf) {
        let (tx, rx) = channel();
        let c = ctx.clone();
        let path = exe.clone();
        thread::spawn(move || {
            let _ = tx.send(sha256_file(&path));
            c.request_repaint();
        });
        self.hash_rx = Some(rx);
        self.pending = Some((script, root, exe));
        self.status = "Verifying the game file…".into();
        self.status_ok = true;
    }

    fn continue_launch(&mut self, ctx: &egui::Context) {
        if self.is_cnf_selected() {
            self.spawn_cnf(ctx);
            return;
        }
        if let Some((script, root, exe)) = self.pending.take() {
            self.begin_verify(ctx, script, root, exe);
        }
    }

    fn spawn_script(&mut self, ctx: &egui::Context, script: &Path, root: &Path, exe: &Path) {
        save_config(&self.cfg);
        let mut cmd = Command::new("powershell");
        cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"])
            .arg(script)
            .arg("-Exe")
            .arg(exe)
            .args(self.cfg.extra_args.split_whitespace())
            .current_dir(root);
        match cmd.spawn() {
            Ok(child) => {
                self.child = Some(child);
                self.status = "Game running".into();
                self.status_ok = true;
                if self.cfg.close_on_launch {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
            Err(_) => {
                self.status = "Could not start".into();
                self.status_ok = false;
            }
        }
    }

    fn poll_launch(&mut self, ctx: &egui::Context) {
        let mut cnf_latest = None;
        if let Some(rx) = &self.cnf_check_rx {
            if let Ok(r) = rx.try_recv() {
                cnf_latest = Some(r);
            }
        }
        if let Some(latest) = cnf_latest {
            self.cnf_check_rx = None;
            let installed = read_cnf_tag(self.cnf_vendor());
            match (latest, installed) {
                (Some(l), Some(i)) if l != i => {
                    self.update_prompt = Some(l);
                    self.status = "New version available".into();
                    self.status_ok = true;
                }
                _ => self.spawn_cnf(ctx),
            }
        }

        let mut remote = None;
        let mut got = false;
        if let Some(rx) = &self.check_rx {
            if let Ok(r) = rx.try_recv() {
                remote = r;
                got = true;
            }
        }
        if got {
            self.check_rx = None;
            let installed = read_installed_sha(self.active_repo());
            match (remote, installed) {
                (Some(r), Some(i)) if !r.eq_ignore_ascii_case(&i) => {
                    self.update_prompt = Some(r);
                    self.status = "New version available".into();
                    self.status_ok = true;
                }
                _ => self.continue_launch(ctx),
            }
        }

        let mut hres = None;
        if let Some(rx) = &self.hash_rx {
            if let Ok(r) = rx.try_recv() {
                hres = Some(r);
            }
        }
        if let Some(r) = hres {
            self.hash_rx = None;
            let pending = self.pending.take();
            match (r, pending) {
                (Ok(h), Some((script, root, exe))) => {
                    if h.eq_ignore_ascii_case(GAME_EXE_SHA256) {
                        self.spawn_script(ctx, &script, &root, &exe);
                    } else {
                        self.status = "Wrong game file (SHA-256 mismatch)".into();
                        self.status_ok = false;
                        self.error_dialog = Some((
                            "Wrong game file".to_string(),
                            format!(
                                "This file is not the genuine game executable: the SHA-256 values do not match.\n\n{}\n\nExpected:\n{}\n\nFound:\n{}\n\nThe game was not started.",
                                exe.display(),
                                GAME_EXE_SHA256,
                                h
                            ),
                        ));
                    }
                }
                (Err(e), _) => {
                    self.status = "Could not verify the game file".into();
                    self.status_ok = false;
                    self.error_dialog = Some((
                        "Could not verify the game file".to_string(),
                        format!("{e}\n\nThe game was not started."),
                    ));
                }
                _ => {}
            }
        }

        let mut vr = None;
        if let Some(rx) = &self.ver_rx {
            if let Ok(r) = rx.try_recv() {
                vr = Some(r);
            }
        }
        if let Some(r) = vr {
            self.ver_rx = None;
            match r {
                Some((tag, url)) if is_newer(&tag, LAUNCHER_VERSION) => {
                    self.ver_msg = format!("New version {tag} available");
                    self.launcher_update = Some((tag, url));
                }
                Some(_) => {
                    if self.ver_manual {
                        self.ver_msg = format!("You are up to date (v{LAUNCHER_VERSION})");
                    }
                }
                None => {
                    if self.ver_manual {
                        self.ver_msg = "Could not reach GitHub".into();
                    }
                }
            }
            self.ver_manual = false;
        }
    }

    fn start_version_check(&mut self, ctx: &egui::Context, manual: bool) {
        if LAUNCHER_REPO.is_empty() {
            if manual {
                self.ver_msg = "No update source configured".into();
            }
            return;
        }
        if self.ver_rx.is_some() {
            return;
        }
        let (tx, rx) = channel();
        let c = ctx.clone();
        thread::spawn(move || {
            let _ = tx.send(fetch_latest_release(LAUNCHER_REPO));
            c.request_repaint();
        });
        self.ver_rx = Some(rx);
        self.ver_manual = manual;
        if manual {
            self.ver_msg = "Checking…".into();
        }
    }

    fn show_dialogs(&mut self, ctx: &egui::Context) {
        let (mut install, mut keep, mut close_err, mut open_new, mut later) = (false, false, false, false, false);
        if self.update_prompt.is_some() {
            let name = self.ports.get(self.cfg.selected_port).map(|p| p.name.clone()).unwrap_or_default();
            egui::Window::new("Update available")
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
                .show(ctx, |ui| {
                    ui.set_max_width(380.0);
                    ui.label(format!("A new version of {name} is available on GitHub."));
                    ui.label("Install it now, or stay on the version you have?");
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button("Install new version").clicked() {
                            install = true;
                        }
                        if ui.button("Keep current version").clicked() {
                            keep = true;
                        }
                    });
                });
        }
        if let Some((title, body)) = self.error_dialog.clone() {
            egui::Window::new(title)
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
                .show(ctx, |ui| {
                    ui.set_max_width(460.0);
                    ui.label(RichText::new(body).color(Color32::from_rgb(255, 120, 110)));
                    ui.add_space(8.0);
                    if ui.button("OK").clicked() {
                        close_err = true;
                    }
                });
        }
        if let Some((tag, _)) = self.launcher_update.clone() {
            egui::Window::new("Iresus Launcher update")
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
                .show(ctx, |ui| {
                    ui.label(format!("Version {tag} is available (you have v{LAUNCHER_VERSION})."));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button("Open download page").clicked() {
                            open_new = true;
                        }
                        if ui.button("Later").clicked() {
                            later = true;
                        }
                    });
                });
        }
        if install {
            self.update_prompt = None;
            self.pending = None;
            self.start_repo_download(ctx, true);
        }
        if keep {
            self.update_prompt = None;
            self.continue_launch(ctx);
        }
        if close_err {
            self.error_dialog = None;
        }
        if open_new {
            if let Some((_, url)) = self.launcher_update.take() {
                ctx.open_url(egui::OpenUrl::new_tab(url));
            }
        }
        if later {
            self.launcher_update = None;
        }
    }

    fn launch(&mut self, ctx: &egui::Context) {
        if self.check_rx.is_some()
            || self.cnf_check_rx.is_some()
            || self.hash_rx.is_some()
            || self.update_prompt.is_some()
            || self.repo_rx.is_some()
        {
            self.status = "Please wait…".into();
            self.status_ok = true;
            return;
        }
        if self.is_cnf_selected() {
            self.launch_cnf(ctx);
            return;
        }
        let repo = self.active_repo().trim().to_string();
        if !repo.is_empty() {
            self.launch_from_repo(ctx, &repo);
            return;
        }
        let raw = self.active_exe().to_string();
        if raw.is_empty() {
            self.status = "No exe for this port".into();
            self.status_ok = false;
            self.show_settings = true;
            return;
        }
        let exe = resolve_path(&raw);
        if !exe.is_file() {
            self.status = "Exe not found".into();
            self.status_ok = false;
            self.show_settings = true;
            return;
        }
        save_config(&self.cfg);
        let dir_raw = self.cfg.port_dirs.get(self.cfg.selected_port).cloned().unwrap_or_default();
        let dir = resolve_path(&dir_raw);
        let workdir = if !dir_raw.is_empty() && dir.is_dir() {
            dir
        } else {
            exe.parent().map(|p| p.to_path_buf()).unwrap_or_else(base_dir)
        };
        match Command::new(&exe).args(self.build_args()).current_dir(workdir).spawn() {
            Ok(child) => {
                self.child = Some(child);
                self.status = "Game running".into();
                self.status_ok = true;
                if self.cfg.close_on_launch {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
            Err(_) => {
                self.status = "Could not start".into();
                self.status_ok = false;
            }
        }
    }

    fn paint_background(&self, ui: &egui::Ui, full: Rect, t: f32, dark: bool) {
        let painter = ui.painter();
        painter.rect_filled(full, 0.0, Color32::from_rgb(8, 8, 8));

        let banner = if dark {
            self.banner_dark.as_ref().or(self.banner_light.as_ref())
        } else {
            self.banner_light.as_ref().or(self.banner_dark.as_ref())
        };
        if let Some(tex) = banner {
            let fade = ease_out((t - self.banner_at) / 1.2);
            let [iw, ih] = tex.size();
            let ia = iw as f32 / ih as f32;
            let sa = full.width() / full.height();
            let (mut uw, mut uh) = if ia > sa { (sa / ia, 1.0) } else { (1.0, ia / sa) };
            let zoom = 1.04 + 0.035 * (0.5 + 0.5 * (t * 0.10).sin());
            uw /= zoom;
            uh /= zoom;
            let cx = (0.5 + 0.012 * (t * 0.06).sin()).clamp(uw / 2.0, 1.0 - uw / 2.0);
            let cy = (0.5 + 0.010 * (t * 0.045).cos()).clamp(uh / 2.0, 1.0 - uh / 2.0);
            let uv = Rect::from_min_max(
                Pos2::new(cx - uw / 2.0, cy - uh / 2.0),
                Pos2::new(cx + uw / 2.0, cy + uh / 2.0),
            );
            painter.image(tex.id(), full, uv, Color32::WHITE.gamma_multiply(fade));
        }

        let (dim_a, left_a, bottom_a) = if dark { (55_u8, 175_u8, 240_u8) } else { (20_u8, 120_u8, 225_u8) };
        painter.rect_filled(full, 0.0, Color32::from_black_alpha(dim_a));
        let bottom = Rect::from_min_max(
            Pos2::new(full.left(), full.top() + full.height() * 0.30),
            full.right_bottom(),
        );
        gradient_rect(
            painter,
            bottom,
            Color32::TRANSPARENT,
            Color32::TRANSPARENT,
            Color32::from_black_alpha(bottom_a),
            Color32::from_black_alpha(bottom_a),
        );
        let left = Rect::from_min_max(
            full.left_top(),
            Pos2::new(full.left() + full.width() * 0.62, full.bottom()),
        );
        gradient_rect(
            painter,
            left,
            Color32::from_black_alpha(left_a),
            Color32::TRANSPARENT,
            Color32::TRANSPARENT,
            Color32::from_black_alpha(left_a),
        );

        draw_particles(painter, full, &self.particles, t, Color32::from_rgb(240, 240, 240), ease_out(t / 2.0));
    }

    fn paint_sidebar(&self, ui: &egui::Ui, full: Rect, t: f32, running: bool, pd: &Palette) {
        let o = full.left_top();
        let e = ease_out((t - 0.05) / 0.6);
        let (a, dx) = (e, -(1.0 - e) * 30.0);
        let painter = ui.painter().clone();
        let cy = o.y + 300.0;

        let pill = Rect::from_center_size(Pos2::new(o.x + 60.0 + dx, cy), vec2(84.0, 92.0));
        painter.rect_filled(pill, Rounding::same(26.0), Color32::from_black_alpha((200.0 * a) as u8));
        painter.rect_stroke(
            pill,
            Rounding::same(26.0),
            Stroke::new(1.0_f32, Color32::from_white_alpha((22.0 * a) as u8)),
        );

        let id = ui.id().with("logo_tile");
        let tile = Rect::from_center_size(pill.center(), vec2(64.0, 64.0));
        let resp = ui.interact(tile, id, egui::Sense::hover());
        let hv = hover_anim(ui.ctx(), id.with("h"), resp.hovered());
        let tile_r = Rect::from_center_size(tile.center(), tile.size() * (1.0 + 0.07 * hv));
        let fill = if self.logo_dark {
            Color32::from_rgb(245, 245, 245)
        } else {
            Color32::from_rgb(28, 28, 28)
        };
        painter.rect_filled(tile_r, Rounding::same(18.0), fill.gamma_multiply(a));
        painter.rect_stroke(
            tile_r,
            Rounding::same(18.0),
            Stroke::new(1.0_f32, pd.accent_edge.gamma_multiply((0.35 + 0.45 * hv) * a)),
        );
        match &self.logo {
            Some(tex) => {
                let [w, h] = tex.size();
                let k = (44.0 / w as f32).min(44.0 / h as f32) * (1.0 + 0.07 * hv);
                let r = Rect::from_center_size(tile_r.center(), vec2(w as f32 * k, h as f32 * k));
                painter.image(
                    tex.id(),
                    r,
                    Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0)),
                    Color32::WHITE.gamma_multiply(a),
                );
            }
            None => {
                painter.text(
                    tile_r.center(),
                    Align2::CENTER_CENTER,
                    "I",
                    FontId::proportional(30.0),
                    pd.accent.gamma_multiply(a),
                );
            }
        }
        resp.on_hover_text("GTA VI");

        let pulse = 0.5 + 0.5 * (t * 2.0).sin();
        let mk = Rect::from_center_size(Pos2::new(pill.right() + 16.0, cy), vec2(4.0, 30.0));
        painter.rect_filled(mk.expand(3.0 + 2.0 * pulse), Rounding::same(8.0), pd.accent.gamma_multiply(0.16 * a));
        painter.rect_filled(mk, Rounding::same(3.0), pd.accent.gamma_multiply(a));
        let lx = o.x + 124.0;
        painter.line_segment(
            [Pos2::new(lx, o.y), Pos2::new(lx, full.bottom())],
            Stroke::new(1.0_f32, Color32::from_white_alpha((14.0 * a) as u8)),
        );

        let orb = Rect::from_min_size(Pos2::new(o.x + 32.0 + dx, full.bottom() - 74.0), vec2(56.0, 56.0));
        painter.rect_filled(orb, Rounding::same(18.0), Color32::from_black_alpha((190.0 * a) as u8));
        painter.rect_stroke(
            orb,
            Rounding::same(18.0),
            Stroke::new(1.0_f32, Color32::from_white_alpha((22.0 * a) as u8)),
        );
        let dot = if !self.status_ok {
            pd.coral
        } else if running {
            pd.accent
        } else {
            pd.mint
        };
        let glow = if running { 0.5 + 0.5 * (t * 3.0).sin() } else { 0.3 };
        painter.circle_filled(orb.center(), 9.0 + 3.0 * glow, dot.gamma_multiply(0.22 * a));
        painter.circle_filled(orb.center(), 5.0, dot.gamma_multiply(a));
        ui.interact(orb, ui.id().with("orb"), egui::Sense::hover())
            .on_hover_text(self.status.clone());
    }

    #[allow(clippy::too_many_arguments)]
    fn paint_hero(
        &mut self,
        ui: &mut egui::Ui,
        full: Rect,
        running: bool,
        t: f32,
        p: &Palette,
        pd: &Palette,
        act: &mut Actions,
    ) {
        let o = full.left_top();
        let painter = ui.painter().clone();
        let entry = self.ports.get(self.cfg.selected_port).cloned();
        let (name, vendors) = match &entry {
            Some(e) => (e.name.clone(), e.vendors),
            None => ("Iresus".to_string(), &[] as &'static [Vendor]),
        };

        if self.title_slots.is_empty() {
            let (slots, row_h) = compute_title_slots(&painter, HERO_X - 4.0);
            self.title_slots = slots;
            self.title_row_h = row_h;
        }
        for (i, &(ch, x, w)) in self.title_slots.iter().enumerate() {
            if ch == ' ' || self.mascot.letter_detached(i) {
                continue;
            }
            let (a, dy) = reveal(t, 0.15 + i as f32 * 0.035);
            let center = o + vec2(x + w * 0.5, TITLE_TOP + self.title_row_h * 0.5 + dy);
            draw_letter(&painter, ch, TITLE_SIZE, center, 0.0, Color32::WHITE.gamma_multiply(a));
        }

        let (a, dy) = reveal(t, 0.35);
        let by = 330.0 + dy;
        let play = Rect::from_min_size(o + vec2(HERO_X, by), vec2(150.0, 42.0));
        let label = if running { "Running" } else { "Play" };
        if play_button_hero(ui, pd, play, label, !running, a, t) {
            act.launch = true;
        }
        let gear = Rect::from_min_size(Pos2::new(play.right() + 12.0, play.top()), vec2(42.0, 42.0));
        if glass_button(ui, gear, "gear", "⚙", 21.0, Color32::WHITE, a) {
            act.toggle_settings = true;
        }
        if running {
            let stop = Rect::from_min_size(Pos2::new(gear.right() + 10.0, play.top()), vec2(74.0, 42.0));
            if glass_button(ui, stop, "stop", "Stop", 14.0, pd.coral, a) {
                act.stop = true;
            }
        }

        let (a, dy) = reveal(t, 0.48);
        let combo_rect = Rect::from_min_size(o + vec2(HERO_X, 384.0 + dy), vec2(236.0, 34.0));
        let sel_vendors: &[Vendor] = vendors;
        let icons_home = self.mascot.icons_home();
        let combo_pos = ui.allocate_new_ui(UiBuilder::new().max_rect(combo_rect), |ui| {
            ui.set_opacity(a);
            {
                let v = ui.visuals_mut();
                v.override_text_color = Some(Color32::WHITE);
                v.widgets.inactive.weak_bg_fill = Color32::from_black_alpha(150);
                v.widgets.inactive.bg_fill = Color32::from_black_alpha(150);
                v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, Color32::from_white_alpha(50));
                v.widgets.hovered.weak_bg_fill = Color32::from_black_alpha(195);
                v.widgets.hovered.bg_fill = Color32::from_black_alpha(195);
                v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, pd.accent_edge);
                v.widgets.open.weak_bg_fill = Color32::from_black_alpha(195);
                v.widgets.open.bg_fill = Color32::from_black_alpha(195);
            }
            ui.spacing_mut().interact_size.y = 34.0;
            ui.spacing_mut().button_padding = vec2(10.0, 8.0);

            let icon_sz = 18.0_f32;
            let icon_gap = 3.0_f32;
            let lead = sel_vendors.len() as f32 * (icon_sz + icon_gap) + 4.0;
            let font = egui::TextStyle::Button.resolve(ui.style());
            let space_w = ui.fonts(|f| f.glyph_width(&font, ' ')).max(1.0);
            let pad = " ".repeat((lead / space_w).ceil() as usize);

            let combo = egui::ComboBox::from_id_salt("port_select")
                .selected_text(format!("{pad}{name}"))
                .width(combo_rect.width())
                .height(280.0)
                .show_ui(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    for (i, entry) in self.ports.iter().enumerate() {
                        let selected = self.cfg.selected_port == i;
                        if port_row(ui, p, &self.icons, entry, selected).clicked() {
                            self.cfg.selected_port = i;
                            ui.close_menu();
                        }
                    }
                });
            let r = combo.response.rect;
            let pt = ui.painter().clone();
            let x = r.left() + ui.spacing().button_padding.x;
            if icons_home {
                draw_vendor_icons(&pt, &self.icons, sel_vendors, x, r.center().y, sel_vendors.len());
            }
            Pos2::new(x - o.x, r.center().y - o.y)
        })
        .inner;
        self.combo_icon = Some(combo_pos);
        self.sel_vendors = vendors;
    }

    fn paint_mascot(&mut self, ui: &egui::Ui, full: Rect, t: f32) {
        if !self.cfg.show_mascot {
            if self.mascot.started {
                self.mascot = Mascot::new();
            }
            return;
        }
        let o = full.left_top();
        let dt = ui.ctx().input(|i| i.stable_dt).clamp(0.0, 0.05);
        let cursor = ui
            .ctx()
            .input(|i| i.pointer.hover_pos())
            .map(|p| Pos2::new(p.x - o.x, p.y - o.y));
        let painter = ui.painter().clone();
        let g = Geo {
            slots: &self.title_slots,
            row_h: self.title_row_h,
            combo_icon: self.combo_icon,
            n_icons: self.sel_vendors.len(),
            x_min: 150.0,
            x_max: full.width() - 70.0,
        };
        if !self.title_slots.is_empty() && t > 1.2 {
            self.mascot.update(dt, t, &g, cursor);
        }
        self.mascot.paint(&painter, o, t, &g, &self.icons, self.sel_vendors, &self.sprites);
    }

    fn paint_titlebar(&self, ui: &mut egui::Ui, full: Rect) {
        let ctx = ui.ctx().clone();
        let bar_h = 36.0;
        let btn_w = 46.0;
        let painter = ui.painter().clone();

        let drag = Rect::from_min_max(full.left_top(), Pos2::new(full.right() - btn_w * 2.0, full.top() + bar_h));
        let resp = ui.interact(drag, ui.id().with("titlebar_drag"), egui::Sense::click_and_drag());
        if resp.drag_started() {
            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }

        let min_r = Rect::from_min_size(Pos2::new(full.right() - btn_w * 2.0, full.top()), vec2(btn_w, bar_h));
        let close_r = Rect::from_min_size(Pos2::new(full.right() - btn_w, full.top()), vec2(btn_w, bar_h));

        let r = ui.interact(min_r, ui.id().with("tb_min"), egui::Sense::click());
        if r.hovered() {
            painter.rect_filled(min_r, 0.0, Color32::from_white_alpha(28));
        }
        let c = min_r.center();
        painter.line_segment(
            [c + vec2(-5.0, 0.0), c + vec2(5.0, 0.0)],
            Stroke::new(1.2_f32, Color32::WHITE),
        );
        if r.clicked() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
        }

        let r = ui.interact(close_r, ui.id().with("tb_close"), egui::Sense::click());
        let ink = if r.hovered() {
            painter.rect_filled(close_r, 0.0, Color32::WHITE);
            Color32::BLACK
        } else {
            Color32::WHITE
        };
        let c = close_r.center();
        let st = Stroke::new(1.2_f32, ink);
        painter.line_segment([c + vec2(-5.0, -5.0), c + vec2(5.0, 5.0)], st);
        painter.line_segment([c + vec2(-5.0, 5.0), c + vec2(5.0, -5.0)], st);
        if r.clicked() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    fn paint_cards(&mut self, ui: &mut egui::Ui, full: Rect, t: f32, pd: &Palette, act: &mut Actions) {
        let o = full.left_top();
        let painter = ui.painter().clone();

        let (a, dy) = reveal(t, 0.82);
        let rect = Rect::from_min_size(o + vec2(HERO_X, 510.0 + dy), vec2(470.0, 170.0));
        section_label(&painter, rect.left_top() - vec2(0.0, 22.0), "LATEST NEWS", a);

        let id = ui.id().with("news_card");
        let resp = ui.interact(rect, id, egui::Sense::click());
        let hv = hover_anim(ui.ctx(), id.with("h"), resp.hovered());
        let clickable = !matches!(self.news, NewsState::Loading);
        glass_card(&painter, rect, if clickable { hv } else { 0.0 }, a, pd.accent_edge);
        if clickable && resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }

        let pad = 18.0;
        let inner_w = rect.width() - 2.0 * pad;
        match &self.news {
            NewsState::Ready(n) => {
                let cc = category_color(pd, &n.category);
                let cg = painter.layout_no_wrap(
                    n.category.to_uppercase(),
                    FontId::proportional(10.5),
                    cc.gamma_multiply(a),
                );
                let pr = Rect::from_min_size(rect.min + vec2(pad, pad), vec2(cg.size().x + 16.0, 20.0));
                painter.rect_filled(pr, Rounding::same(10.0), cc.gamma_multiply(0.18 * a));
                painter.rect_stroke(pr, Rounding::same(10.0), Stroke::new(1.0_f32, cc.gamma_multiply(0.7 * a)));
                painter.galley(
                    Pos2::new(pr.left() + 8.0, pr.center().y - cg.size().y / 2.0),
                    cg,
                    cc,
                );
                painter.text(
                    Pos2::new(rect.right() - pad, pr.center().y),
                    Align2::RIGHT_CENTER,
                    n.pretty_date(),
                    FontId::proportional(11.5),
                    pd.muted.gamma_multiply(a),
                );
                let ty = pr.bottom() + 10.0;
                let th = text_block(
                    &painter,
                    Pos2::new(rect.left() + pad, ty),
                    &n.title,
                    16.0,
                    Color32::WHITE.gamma_multiply(a),
                    inner_w,
                    2,
                );
                text_block(
                    &painter,
                    Pos2::new(rect.left() + pad, ty + th + 6.0),
                    &n.dek,
                    12.5,
                    pd.muted.gamma_multiply(a),
                    inner_w,
                    3,
                );
                if resp.clicked() {
                    act.open_url = Some(n.url());
                }
            }
            NewsState::Loading => {
                for (i, w) in [0.35_f32, 0.95, 0.8, 0.6].iter().enumerate() {
                    let y = rect.top() + pad + i as f32 * 26.0;
                    let r = Rect::from_min_size(Pos2::new(rect.left() + pad, y), vec2(inner_w * w, 12.0));
                    let k = 0.5 + 0.5 * (t * 3.0 - i as f32 * 0.6).sin();
                    painter.rect_filled(r, Rounding::same(6.0), Color32::from_white_alpha(((14.0 + 22.0 * k) * a) as u8));
                }
            }
            NewsState::Failed => {
                painter.text(
                    rect.center() - vec2(0.0, 10.0),
                    Align2::CENTER_CENTER,
                    "Couldn't reach portwatch-vi.xyz",
                    FontId::proportional(14.0),
                    Color32::WHITE.gamma_multiply(a),
                );
                painter.text(
                    rect.center() + vec2(0.0, 12.0),
                    Align2::CENTER_CENTER,
                    "Click to retry",
                    FontId::proportional(12.0),
                    pd.muted.gamma_multiply(a),
                );
                if resp.clicked() {
                    act.retry_news = true;
                }
            }
        }

        let (a, dy) = reveal(t, 0.95);
        let rect = Rect::from_min_size(o + vec2(HERO_X + 494.0, 510.0 + dy), vec2(330.0, 170.0));
        section_label(&painter, rect.left_top() - vec2(0.0, 22.0), "SYSTEM", a);
        glass_card(&painter, rect, 0.0, a, pd.accent_edge);

        let x = rect.left() + 18.0;
        let key_w = 78.0;
        let val_w = rect.width() - 36.0 - key_w;
        let row = |y: f32, key: &str, val: &str, col: Color32| -> f32 {
            painter.text(
                Pos2::new(x, y + 1.0),
                Align2::LEFT_TOP,
                key,
                FontId::proportional(11.5),
                pd.muted.gamma_multiply(a),
            );
            let h = text_block(&painter, Pos2::new(x + key_w, y), val, 12.5, col.gamma_multiply(a), val_w, 2);
            h.max(15.0) + 7.0
        };
        let white = Color32::WHITE;
        let mut y = rect.top() + 16.0;
        if let Some(e) = self.ports.get(self.cfg.selected_port) {
            let kind = if e.stable { "Stable" } else { "Unstable" };
            y += row(y, "BUILD", &format!("{} · {kind}", e.name), white);
        }
        match &self.sys {
            None => {
                y += row(y, "GPU", "Detecting…", pd.muted);
            }
            Some(info) => {
                if info.gpus.is_empty() {
                    y += row(y, "GPU", "not detected", white);
                }
                for g in info.gpus.iter().take(2) {
                    let v = match g.vram {
                        Some(v) => format!("{} ({} VRAM)", g.name, fmt_gb(v)),
                        None => g.name.clone(),
                    };
                    y += row(y, "GPU", &v, white);
                }
                let ram = info.ram.map(fmt_gb).unwrap_or_else(|| "unknown".to_string());
                y += row(y, "RAM", &ram, white);
            }
        }
        let (txt, col) = match self.exe_state {
            ExeState::Ready => ("Ready", pd.mint),
            ExeState::Unset => ("Not set — open settings", pd.coral),
            ExeState::Missing => ("File not found", pd.coral),
        };
        row(y, "EXE", txt, col);

        painter.text(
            full.right_bottom() - vec2(24.0, 16.0),
            Align2::RIGHT_BOTTOM,
            format!("Iresus Launcher v{}", env!("CARGO_PKG_VERSION")),
            FontId::proportional(11.0),
            Color32::from_white_alpha(90),
        );
    }

    fn settings_window(&mut self, ctx: &egui::Context, p: &Palette) {
        let mut open = self.show_settings;
        let mut want_dl = false;
        let mut want_ver = false;
        let mut want_nv = false;
        let sel_is_cnf = self.is_cnf_selected();
        let cnf_v = self.cnf_vendor();
        let cnf_gpu_note = match &self.sys {
            None => "Detecting your GPU…".to_string(),
            Some(info) => info
                .gpus
                .iter()
                .map(|g| g.name.clone())
                .collect::<Vec<_>>()
                .join(" + "),
        };
        egui::Window::new("Settings")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .default_width(520.0)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .max_height(520.0)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.set_width(500.0);
                        ui.spacing_mut().item_spacing.y = 12.0;
                        let sel = self.cfg.selected_port;
                        let title = self.ports.get(sel).map(|e| e.name.clone()).unwrap_or_default();

                        card(ui, p, &format!("{title} · files"), |ui| {
                            let full_w = ui.available_width();
                            let has_repo = !self.cfg.port_repos[sel].trim().is_empty();
                            let hint_exe = if has_repo {
                                "Select game_scarlett_master.exe (your own dump)"
                            } else {
                                "Select the executable for this port"
                            };
                            let hint_dir = "Select the game directory for this port";
                            if sel_is_cnf {
                                small_label(ui, p, "Game folder (the one with game_scarlett_master.exe, the .rpf files and data)");
                                if path_row(
                                    ui,
                                    p,
                                    full_w,
                                    &mut self.cfg.port_dirs[sel],
                                    "Select your unpacked game folder",
                                ) {
                                    if let Some(path) = rfd::FileDialog::new()
                                        .set_directory(base_dir())
                                        .pick_folder()
                                    {
                                        self.cfg.port_dirs[sel] = make_relative(path);
                                    }
                                }
                                let raw = self.cfg.port_dirs[sel].trim();
                                if !raw.is_empty()
                                    && !resolve_path(raw).join("game_scarlett_master.exe").is_file()
                                {
                                    ui.label(
                                        RichText::new("game_scarlett_master.exe not found in this folder")
                                            .color(Color32::from_rgb(255, 120, 110)),
                                    );
                                }
                            } else if path_row(ui, p, full_w, &mut self.cfg.port_exes[sel], hint_exe) {
                                if let Some(path) = rfd::FileDialog::new()
                                    .add_filter("Executable", &["exe"])
                                    .set_directory(base_dir())
                                    .pick_file()
                                {
                                    self.cfg.port_exes[sel] = make_relative(path);
                                }
                            }
                            if !sel_is_cnf
                                && path_row(ui, p, full_w, &mut self.cfg.port_dirs[sel], hint_dir)
                            {
                                if let Some(path) = rfd::FileDialog::new()
                                    .set_directory(base_dir())
                                    .pick_folder()
                                {
                                    self.cfg.port_dirs[sel] = make_relative(path);
                                }
                            }
                            small_label(ui, p, "GitHub repository (downloaded here, started from its own files)");
                            ui.add_sized(
                                vec2(full_w, 28.0),
                                egui::TextEdit::singleline(&mut self.cfg.port_repos[sel])
                                    .hint_text("https://github.com/owner/repo (empty = use the exe above)")
                                    .vertical_align(Align::Center),
                            );
                            let busy = self.repo_rx.is_some();
                            let valid = parse_github(&self.cfg.port_repos[sel]).is_some();
                            let installed = if sel_is_cnf {
                                cnf_installed(cnf_v)
                            } else {
                                repo_root(&self.cfg.port_repos[sel]).map_or(false, |r| r.is_dir())
                            };
                            ui.horizontal(|ui| {
                                let label = if installed { "Update" } else { "Download" };
                                if ui.add_enabled(!busy && valid, egui::Button::new(label)).clicked() {
                                    want_dl = true;
                                }
                                let msg = if self.repo_msg.is_empty() && installed {
                                    "Downloaded".to_string()
                                } else {
                                    self.repo_msg.clone()
                                };
                                ui.label(RichText::new(msg).color(p.muted));
                            });
                        });

                        if sel_is_cnf {
                            card(ui, p, "CNF/larp · build", |ui| {
                                let w = ui.available_width();
                                small_label(ui, p, "GPU build to download");
                                if let Some(i) = segmented(
                                    ui, p, "cnf_vendor",
                                    &["Auto", "NVIDIA", "AMD"],
                                    self.cfg.cnf_vendor as usize, w, 30.0,
                                ) {
                                    self.cfg.cnf_vendor = i as u8;
                                }
                                let using = if cnf_v == Vendor::Nvidia { "NVIDIA" } else { "AMD" };
                                small_label(ui, p, &format!("Using the {using} build · {cnf_gpu_note}"));
                                small_label(ui, p, "Profile (VRAM)");
                                if let Some(i) = segmented(
                                    ui, p, "cnf_console",
                                    &["Auto", "Series X (16 GB+)", "Series S (8-12 GB)"],
                                    self.cfg.cnf_console as usize, w, 30.0,
                                ) {
                                    self.cfg.cnf_console = i as u8;
                                }
                                if cnf_v == Vendor::Nvidia {
                                    ui.add_space(2.0);
                                    small_label(
                                        ui,
                                        p,
                                        "NVIDIA, once: raises the driver shader heap (avoids exit -2005270523).",
                                    );
                                    if ui
                                        .add_enabled(
                                            cnf_installed(Vendor::Nvidia),
                                            egui::Button::new("Apply NVIDIA shader heap fix (admin)"),
                                        )
                                        .clicked()
                                    {
                                        want_nv = true;
                                    }
                                }
                            });
                        }

                        card(ui, p, "Display", |ui| {
                            small_label(ui, p, "Mode");
                            let mode_idx = match self.cfg.mode {
                                Mode::Fullscreen => 0,
                                Mode::Borderless => 1,
                                Mode::Windowed => 2,
                            };
                            let w = ui.available_width();
                            if let Some(i) = segmented(
                                ui, p, "mode",
                                &["Fullscreen", "Borderless", "Windowed"],
                                mode_idx, w, 32.0,
                            ) {
                                self.cfg.mode = [Mode::Fullscreen, Mode::Borderless, Mode::Windowed][i];
                            }
                            small_label(ui, p, "Resolution");
                            ui.horizontal(|ui| {
                                ui.add(
                                    egui::DragValue::new(&mut self.cfg.width)
                                        .range(640..=7680)
                                        .speed(8.0)
                                        .suffix(" px"),
                                );
                                ui.label(RichText::new("×").color(p.muted));
                                ui.add(
                                    egui::DragValue::new(&mut self.cfg.height)
                                        .range(480..=4320)
                                        .speed(8.0)
                                        .suffix(" px"),
                                );
                            });
                        });

                        card(ui, p, "Launch", |ui| {
                            small_label(ui, p, "Launch arguments");
                            let w = ui.available_width();
                            ui.add_sized(
                                vec2(w, 28.0),
                                egui::TextEdit::singleline(&mut self.cfg.extra_args)
                                    .font(egui::TextStyle::Monospace)
                                    .hint_text("Optional")
                                    .vertical_align(Align::Center),
                            );
                            ui.checkbox(&mut self.cfg.close_on_launch, "Close launcher when the game starts");
                        });

                        card(ui, p, "Appearance", |ui| {
                            let theme_idx = match self.cfg.theme {
                                ThemeChoice::System => 0,
                                ThemeChoice::Light => 1,
                                ThemeChoice::Dark => 2,
                            };
                            let w = ui.available_width();
                            if let Some(i) = segmented(ui, p, "theme", &["System", "Light", "Dark"], theme_idx, w, 30.0) {
                                self.cfg.theme = [ThemeChoice::System, ThemeChoice::Light, ThemeChoice::Dark][i];
                            }
                            ui.add_space(4.0);
                            if ui.checkbox(&mut self.cfg.show_mascot, "Show the little character").changed() {
                                save_config(&self.cfg);
                            }
                        });

                        card(ui, p, "About", |ui| {
                            ui.label(format!("Iresus Launcher v{LAUNCHER_VERSION}"));
                            ui.horizontal(|ui| {
                                let can = !LAUNCHER_REPO.is_empty() && self.ver_rx.is_none();
                                if ui.add_enabled(can, egui::Button::new("Check for updates")).clicked() {
                                    want_ver = true;
                                }
                                let msg = if LAUNCHER_REPO.is_empty() {
                                    "No update source configured".to_string()
                                } else {
                                    self.ver_msg.clone()
                                };
                                ui.label(RichText::new(msg).color(p.muted));
                            });
                        });
                    });
            });
        self.show_settings = open;
        if want_dl {
            self.start_repo_download(ctx, false);
        }
        if want_nv {
            self.run_nv_profile();
        }
        if want_ver {
            self.start_version_check(ctx, true);
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        let running = self.is_running();
        let t = self.t0.elapsed().as_secs_f32();

        if let Some(info) = self.sys_rx.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.sys = Some(info);
            self.sys_rx = None;
        }
        if let Some(assets) = self.assets_rx.as_ref().and_then(|rx| rx.try_recv().ok()) {
            if let Some(img) = assets.banner_dark {
                self.banner_dark = Some(ctx.load_texture("banner_dark", img, TextureOptions::LINEAR));
                self.banner_at = t;
            }
            if let Some(img) = assets.banner_light {
                self.banner_light = Some(ctx.load_texture("banner_light", img, TextureOptions::LINEAR));
                self.banner_at = t;
            }
            if let Some((img, dark)) = assets.logo {
                self.logo = Some(ctx.load_texture("iresus_logo", img, TextureOptions::LINEAR));
                self.logo_dark = dark;
            }
            self.assets_rx = None;
        }
        if let Some(res) = self.news_rx.as_ref().and_then(|rx| rx.try_recv().ok()) {
            match res {
                Ok(n) => self.news = NewsState::Ready(n),
                Err(_) => {
                    if !matches!(self.news, NewsState::Ready(_)) {
                        self.news = NewsState::Failed;
                    }
                }
            }
            self.news_rx = None;
        }
        if self.news_rx.is_none() && self.news_fetched_at.elapsed() > NEWS_REFRESH {
            self.start_news_fetch(ctx);
        }
        if self.exe_checked.elapsed() > Duration::from_secs(1) {
            self.exe_state = self.compute_exe_state();
            self.exe_checked = Instant::now();
        }

        self.poll_repo(ctx);
        self.poll_launch(ctx);
        if self.round_tries < 60 && t > 0.2 {
            self.round_tries = if round_window() { 999 } else { self.round_tries + 1 };
        }

        let dark = match self.cfg.theme {
            ThemeChoice::Dark => true,
            ThemeChoice::Light => false,
            ThemeChoice::System => ctx.input(|i| i.raw.system_theme) != Some(egui::Theme::Light),
        };
        let p = palette(dark);
        let pd = palette(true);
        apply_style(ctx, &p, dark);

        let mut act = Actions::default();
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(Color32::from_rgb(8, 8, 8)))
            .show(ctx, |ui| {
                let full = ui.max_rect();
                self.paint_background(ui, full, t, dark);
                self.paint_sidebar(ui, full, t, running, &pd);
                self.paint_hero(ui, full, running, t, &p, &pd, &mut act);
                self.paint_cards(ui, full, t, &pd, &mut act);
                self.paint_mascot(ui, full, t);
                self.paint_titlebar(ui, full);
            });

        if self.show_settings {
            self.settings_window(ctx, &p);
        }
        self.show_dialogs(ctx);

        if act.toggle_settings {
            self.show_settings = !self.show_settings;
        }
        if act.retry_news {
            self.start_news_fetch(ctx);
        }
        if let Some(url) = act.open_url {
            ctx.open_url(egui::OpenUrl::new_tab(url));
        }
        if act.stop {
            if let Some(c) = &mut self.child {
                let mut k = Command::new("taskkill");
                k.args(["/PID", &c.id().to_string(), "/T", "/F"]);
                hide_window(&mut k);
                let _ = k.output();
                let _ = c.kill();
            }
        }
        if act.launch {
            self.launch(ctx);
        }

        ctx.request_repaint_after(Duration::from_millis(16));
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        save_config(&self.cfg);
    }
}

fn main() -> eframe::Result<()> {
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([WIN_W, WIN_H])
        .with_resizable(false)
        .with_decorations(false)
        .with_maximize_button(false);
    if let Some(icon) = load_icon() {
        viewport = viewport.with_icon(icon);
    }
    let opts = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "Iresus Launcher",
        opts,
        Box::new(|cc| Ok(Box::new(App::new(cc.egui_ctx.clone())))),
    )
}
