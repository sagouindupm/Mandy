//! Sagouindupm | VIctory: the graphical launcher for novices (Tauri), here VIctory S on the Neo engine. The window
//! (launcher/src) shows the state and asks; everything that touches the system is here, in Rust: reading
//! series-s/reglages.json and lanceur.json, the checks, the long tasks as child processes, launching the game
//! through Neo's `victory play` with the player's choices (settings::neo_plan).

mod jobs;
mod msg;
mod paths;
mod profile;
mod settings;
mod sys;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

use serde::Serialize;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;

use jobs::{Jobs, Spec};
use msg::Msg;
use paths::Paths;
use profile::{Hardware, Profile};
use settings::{DlssMode, GameCheck, Moteur, Reglages, SeriesSSize, Settings, choice, framegen_dir, line_plan, streamline_dir, write_victory_toml};

struct App {
    paths: Paths,
    jobs: Jobs,
    facts: Mutex<Option<sys::Facts>>,
    last_game_log: Mutex<Option<PathBuf>>,
    /// `--preview <dir>`: the window shows each page in turn and saves a screenshot of it in <dir>, then closes.
    preview: Option<PathBuf>,
}

/// This launcher's version (launcher/src-tauri/Cargo.toml, the same as the package's).
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// What the profile is computed from: the checks once done (graphics card), else RAM and threads only.
fn hardware_of(f: Option<&sys::Facts>) -> Hardware {
    Hardware {
        ram_bytes: sys::total_ram(),
        vram_bytes: f.map(|f| f.vram.max(0.0) as u64).unwrap_or(0),
        threads: f.map(|f| f.threads).filter(|&t| t > 0).unwrap_or_else(sys::threads),
        gpu_name: f.map(|f| f.gpu_name.clone()).unwrap_or_default(),
        avx2: f.map(|f| f.avx2),
    }
}

/// The hardware for a task that starts victory.exe: the checks are done first if they were not.
fn hardware(app: &App) -> Hardware {
    let mut f = app.facts.lock().unwrap();
    if f.is_none() {
        *f = Some(sys::facts());
    }
    hardware_of(f.as_ref())
}

type Res<T> = Result<T, String>;

// ------------------------------------------------------------------ snapshot: everything the window shows

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SettingsView {
    game_exe: String,
    shaders_dir: String,
    shaders_ready: bool,
    parties: i64,
    dlss_dir: String,
    dlss_mode: String,
    pipelines_parties: i64,
    pipelines_when: Option<i64>,
    nv_cache_ok: bool,
    ancien_plan: String,
    /// The shared list the last « warm --used » built (« nom:taille »), and the one whose shaders are in the cache.
    pipelines_liste: String,
    pipelines_import: String,
    /// The window's language, « langue » in lanceur.json: "en" (default) or "fr".
    langue: String,
    /// Frame generation (« framegen » in lanceur.json), its kind and its multiplier.
    framegen: bool,
    fg_type: String,
    fg_x: String,
    /// Keys by their printed letter, not their place (« clavier_lettres » in lanceur.json).
    clavier_lettres: bool,
    /// The mouse captured by the game window (« capture_souris », on by default).
    capture_souris: bool,
    /// The game window fills the screen from the start (« plein_ecran », off by default; F11 switches in game).
    plein_ecran: bool,
    /// victory play's options: the console profile, the Series X picture, the frame-rate cap, the light estimate.
    console: String,
    res_x: String,
    fps_cap: String,
    lumiere: String,
    /// The engine chosen (« moteur »), and every pipeline prepared rather than those earlier games used (« pipelines_tous »).
    moteur: String,
    pipelines_tous: bool,
}

/// Frame generation on this PC (« framegen » in reglages.json).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FramegenView {
    /// "fsr3" (RTX 20/30: AMD's FSR 3), "nvidia" (RTX 40/50: DLSS Frame Generation) or "" (not offered here).
    kind: String,
    /// The launcher's folder for NVIDIA's files and what it still lacks (fetched by the "framegen" task).
    dir: String,
    files_ok: bool,
    missing: Vec<String>,
    /// AMD's FSR 3 files are there (fetched by the "fsr" task, `victory get-fsr`), and where.
    amd_ok: bool,
    amd_dir: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct GroupView {
    id: String,
    titre: String,
    note: String,
    env: Vec<(String, String)>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProfileView {
    #[serde(flatten)]
    profile: Profile,
    /// The graphics card is not checked yet: the profile will change once it is.
    pending: bool,
    /// What the player copies into a feedback report.
    text: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Snapshot {
    root: String,
    exe_path: String,
    /// The downloaded package: victory.exe is included (engine\victory.exe).
    packaged: bool,
    version: String,
    /// The hardware profile of this PC (series-s/reglages.json, « materiel »).
    hardware: Option<ProfileView>,
    /// victory.exe's date (Unix ms), if compiled.
    exe_built: Option<u64>,
    reglages_error: Option<String>,
    settings: SettingsView,
    /// The game is set and its copy complete.
    game_ok: bool,
    /// The copy of the game, checked (« jeu » in reglages.json); None when none is set.
    game_check: Option<GameCheck>,
    /// Shaders the last translation put in the cache (from its log), and the least a complete copy gives.
    shaders_count: Option<i64>,
    shaders_min: i64,
    /// NVIDIA's Streamline files for DLSS: there (the launcher's folder or the one chosen), and which.
    dlss_ok: bool,
    streamline_dir: String,
    dlss_missing: Vec<String>,
    ram_bytes: u64,
    power_line: String,
    last_log: Option<String>,
    logs_dir: String,
    profil: String,
    groups: Vec<GroupView>,
    low_ram_note: String,
    low_ram_below_gb: f64,
    low_ram_env: Vec<(String, String)>,
    dlss_note: String,
    dlss_modes: Vec<DlssMode>,
    framegen: Option<FramegenView>,
    /// The Series S picture sizes and the DLSS mode of each (« neo.tailles_s »).
    sizes_s: Vec<SeriesSSize>,
    /// What victory play gets now: its options and the switches given with --set.
    applied: Vec<(String, String)>,
    /// The command line, as the log shows it.
    play_line: String,
    running: Option<String>,
    warm_done: bool,
    cache_dir: String,
    cache_inherited: bool,
    /// The engines the launcher can start (« moteurs » in reglages.json), and the one chosen.
    moteurs: Vec<Moteur>,
    moteur: Option<Moteur>,
}

/// A key of lanceur.json for the chosen engine: its preparation is its own (its caches are). The first engine keeps
/// the plain keys (what earlier versions wrote); the others « key@id ».
fn engine_key(p: &Paths, s: &Settings, k: &str) -> String {
    let ids = Reglages::load(p).ok().and_then(|r| Some((r.moteur(s)?.id.clone(), r.moteurs.first()?.id.clone())));
    match ids {
        Some((id, first)) if id != first => format!("{k}@{id}"),
        _ => k.to_string(),
    }
}

fn mtime_ms(p: &Path) -> Option<u64> {
    let t = std::fs::metadata(p).ok()?.modified().ok()?;
    t.duration_since(std::time::UNIX_EPOCH).ok().map(|d| d.as_millis() as u64)
}

fn last_game_log(app: &App) -> Option<PathBuf> {
    if let Some(p) = app.last_game_log.lock().unwrap().clone().filter(|p| p.is_file()) {
        return Some(p);
    }
    std::fs::read_dir(&app.paths.logs)
        .ok()?
        .flatten()
        .filter(|e| {
            let n = e.file_name().to_string_lossy().to_string();
            n.starts_with("partie_") && n.ends_with(".log")
        })
        .max_by_key(|e| e.metadata().and_then(|m| m.modified()).ok())
        .map(|e| e.path())
}

fn kv(m: &serde_json::Map<String, serde_json::Value>) -> Vec<(String, String)> {
    m.iter().map(|(k, v)| (k.clone(), v.as_str().map(str::to_owned).unwrap_or_else(|| v.to_string()))).collect()
}

#[tauri::command]
fn snapshot(app: State<'_, App>) -> Res<Snapshot> {
    let p = &app.paths;
    let s = Settings::load(p);
    let reglages = Reglages::load(p);
    let facts = app.facts.lock().unwrap().clone();
    let hw = hardware_of(facts.as_ref());
    let ram = hw.ram_bytes;
    let dlss_dir = s.str("dlss_dir");
    let mut snap = Snapshot {
        root: p.root.display().to_string(),
        exe_path: p.exe.display().to_string(),
        packaged: p.packaged,
        version: VERSION.to_string(),
        hardware: None,
        exe_built: p.exe.is_file().then(|| mtime_ms(&p.exe)).flatten(),
        reglages_error: reglages.as_ref().err().cloned(),
        settings: SettingsView {
            game_exe: s.str("game_exe"),
            shaders_dir: s.str("shaders_dir"),
            shaders_ready: s.bool(&engine_key(p, &s, "shaders_ready")),
            parties: s.int(&engine_key(p, &s, "parties")),
            dlss_dir: dlss_dir.clone(),
            dlss_mode: s.str("dlss_mode"),
            pipelines_parties: s.0.get(&engine_key(p, &s, "pipelines_parties")).and_then(|v| v.as_i64()).unwrap_or(-1),
            pipelines_when: s.0.get(&engine_key(p, &s, "pipelines_when")).and_then(|v| v.as_i64()),
            nv_cache_ok: s.bool("nv_cache_ok"),
            ancien_plan: s.str("ancien_plan"),
            pipelines_liste: s.str("pipelines_liste"),
            pipelines_import: s.str("pipelines_import"),
            langue: lang_of(&s).to_string(),
            framegen: s.bool("framegen"),
            fg_type: choice(&s, "fg_type"),
            fg_x: choice(&s, "fg_x"),
            clavier_lettres: s.bool("clavier_lettres"),
            capture_souris: !matches!(s.0.get("capture_souris"), Some(serde_json::Value::Bool(false))),
            plein_ecran: s.bool("plein_ecran"),
            console: choice(&s, "console"),
            res_x: choice(&s, "res_x"),
            fps_cap: choice(&s, "fps_cap"),
            lumiere: choice(&s, "lumiere"),
            moteur: s.str("moteur"),
            pipelines_tous: s.bool("pipelines_tous"),
        },
        game_ok: game_ready(p, &s),
        game_check: game_check(p, &s),
        shaders_count: shaders_count(p, &s),
        shaders_min: reglages.as_ref().map(|r| r.jeu.shaders_min).unwrap_or(0),
        dlss_ok: false,
        streamline_dir: String::new(),
        dlss_missing: Vec::new(),
        ram_bytes: ram,
        power_line: sys::power_line().to_string(),
        last_log: last_game_log(&app).map(|p| p.display().to_string()),
        logs_dir: p.logs.display().to_string(),
        profil: String::new(),
        groups: Vec::new(),
        low_ram_note: String::new(),
        low_ram_below_gb: 24.0,
        low_ram_env: Vec::new(),
        dlss_note: String::new(),
        dlss_modes: Vec::new(),
        framegen: None,
        sizes_s: Vec::new(),
        applied: Vec::new(),
        play_line: String::new(),
        running: app.jobs.running(),
        warm_done: false,
        cache_dir: String::new(),
        cache_inherited: std::env::var_os("VICTORY_CACHE_DIR").is_some_and(|v| !v.is_empty()),
        moteurs: Vec::new(),
        moteur: None,
    };
    if let Ok(r) = &reglages {
        let streamline = streamline_dir(p, r, &s);
        snap.dlss_ok = streamline.is_some();
        snap.streamline_dir = streamline.as_ref().map(|d| d.display().to_string()).unwrap_or_default();
        let fg_dir = framegen_dir(p, r);
        if !snap.dlss_ok {
            // What the launcher's folder lacks for DLSS (the player's own folder is checked when chosen).
            snap.dlss_missing = std::iter::once(r.dlss.fichier_requis.clone())
                .chain(r.framegen.fichiers_dlss.iter().cloned())
                .filter(|f| !fg_dir.join(f).is_file())
                .collect();
        }
        snap.profil = r.profil.clone();
        snap.groups =
            r.groupes.iter().map(|g| GroupView { id: g.id.clone(), titre: g.titre.clone(), note: g.note.clone(), env: kv(&g.env) }).collect();
        snap.low_ram_note = r.petite_ram.note.clone();
        snap.low_ram_below_gb = r.petite_ram.moins_de_go;
        snap.low_ram_env = kv(&r.petite_ram.env);
        snap.dlss_note = r.dlss.note.clone();
        snap.dlss_modes = r.dlss.modes.clone();
        snap.sizes_s = r.neo.tailles_s.clone();
        let missing = r.framegen.missing(&fg_dir);
        snap.framegen = Some(FramegenView {
            kind: r.framegen.kind(&hw.gpu_name).to_string(),
            dir: fg_dir.display().to_string(),
            files_ok: missing.is_empty(),
            missing,
            amd_ok: r.framegen.amd.files_ok(),
            amd_dir: r.framegen.amd.dir().display().to_string(),
        });
        let prof = settings::profile(r, &hw);
        let text = profile_text(&prof, &s, r, snap.dlss_ok);
        snap.hardware = Some(ProfileView { profile: prof, pending: facts.is_none(), text });
        let plan = settings::plan(p, r, &s, &hw);
        snap.exe_path = plan.exe.display().to_string();
        snap.exe_built = plan.exe.is_file().then(|| mtime_ms(&plan.exe)).flatten();
        snap.applied = plan.shown;
        snap.play_line = plan.args.iter().map(|a| quote_arg(a)).collect::<Vec<_>>().join(" ");
        snap.cache_dir = r.cache_dir(&s).display().to_string();
        snap.warm_done = r.cache_dir(&s).join("pipelines").join("warm-done.txt").is_file();
        snap.moteurs = r.moteurs.clone();
        snap.moteur = r.moteur(&s).cloned();
    }
    Ok(snap)
}

// ------------------------------------------------------------------ checks

#[tauri::command]
async fn facts(app: AppHandle) -> Res<sys::Facts> {
    let f = tauri::async_runtime::spawn_blocking(sys::facts).await.map_err(|e| e.to_string())?;
    *app.state::<App>().facts.lock().unwrap() = Some(f.clone());
    Ok(f)
}

// ------------------------------------------------------------------ the game's folder

/// The copy of the game set in lanceur.json, checked; None when none is set (or reglages.json is unreadable).
fn game_check(p: &Paths, s: &Settings) -> Option<GameCheck> {
    let exe = s.str("game_exe");
    if exe.is_empty() {
        return None;
    }
    Some(Reglages::load(p).ok()?.jeu.check(&exe))
}

/// The game is set, its exe is there and the copy is complete.
fn game_ready(p: &Paths, s: &Settings) -> bool {
    s.game_ok() && game_check(p, s).is_none_or(|c| c.complete)
}

/// Shaders in the cache after the last translation: lanceur.json (shaders_count), else its log.
fn shaders_count(p: &Paths, s: &Settings) -> Option<i64> {
    match s.0.get(&engine_key(p, s, "shaders_count")).and_then(|v| v.as_i64()) {
        Some(n) => Some(n),
        None if s.bool(&engine_key(p, s, "shaders_ready")) && engine_key(p, s, "shaders_ready") == "shaders_ready" => settings::shaders_count_from_log(&p.logs.join("shaders_traduction.txt")),
        None => None,
    }
}

fn set_game_path(app: &App, path: &str) -> Res<()> {
    let p = Path::new(path);
    if !p.is_file() || !path.to_lowercase().ends_with(".exe") {
        return Err(Msg::new("err.fileNotFound").with("path", path).into());
    }
    // An incomplete copy (the exe alone, a few archives) is refused with what is missing.
    if let Ok(r) = Reglages::load(&app.paths) {
        let c = r.jeu.check(path);
        if !c.complete {
            return Err(c.problem_err());
        }
    }
    let mut s = Settings::load(&app.paths);
    s.set("game_exe", path);
    write_victory_toml(&app.paths, path)?;
    s.save(&app.paths)
}

/// Every game_scarlett_master.exe found, checked: complete copies first, then the largest.
#[tauri::command]
async fn find_games(handle: AppHandle) -> Res<Vec<GameCheck>> {
    tauri::async_runtime::spawn_blocking(move || {
        let app = handle.state::<App>();
        let rule = Reglages::load(&app.paths).ok().map(|r| r.jeu);
        let mut found: Vec<GameCheck> = sys::find_games()
            .into_iter()
            .map(|exe| match &rule {
                Some(rule) => rule.check(&exe),
                None => GameCheck { path: exe, complete: true, ..Default::default() },
            })
            .collect();
        found.sort_by(|a, b| b.complete.cmp(&a.complete).then(b.size_gb.total_cmp(&a.size_gb)));
        found
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
fn set_game(app: State<'_, App>, path: String) -> Res<()> {
    set_game_path(&app, &path)
}

/// `title` and `filter`: the dialog's texts, in the window's language.
#[tauri::command]
async fn pick_game(handle: AppHandle, title: String, filter: String) -> Res<Option<String>> {
    let h = handle.clone();
    let picked = tauri::async_runtime::spawn_blocking(move || {
        let mut d = h.dialog().file().set_title(title).add_filter(filter, &["exe"]);
        if let Some(w) = h.get_webview_window("main") {
            d = d.set_parent(&w);
        }
        d.blocking_pick_file()
    })
    .await
    .map_err(|e| e.to_string())?;
    let Some(path) = picked.and_then(|f| f.into_path().ok()) else { return Ok(None) };
    let path = path.display().to_string();
    set_game_path(&handle.state::<App>(), &path)?;
    Ok(Some(path))
}

// ------------------------------------------------------------------ DLSS

/// `title`: the dialog's title, in the window's language.
#[tauri::command]
async fn pick_dlss(handle: AppHandle, title: String) -> Res<Option<String>> {
    let h = handle.clone();
    let picked = tauri::async_runtime::spawn_blocking(move || {
        let mut d = h.dialog().file().set_title(title);
        if let Some(w) = h.get_webview_window("main") {
            d = d.set_parent(&w);
        }
        d.blocking_pick_folder()
    })
    .await
    .map_err(|e| e.to_string())?;
    let Some(dir) = picked.and_then(|f| f.into_path().ok()) else { return Ok(None) };
    let app = handle.state::<App>();
    let r = Reglages::load(&app.paths)?;
    let dir = dir.display().to_string();
    if !r.dlss_dir_ok(&dir) {
        return Err(Msg::new("err.dlssFileMissing").with("file", r.dlss.fichier_requis.as_str()).into());
    }
    let mut s = Settings::load(&app.paths);
    s.set("dlss_dir", dir.clone());
    s.save(&app.paths)?;
    Ok(Some(dir))
}

/// "off" (the game's own 720, no DLSS) or a DLSS mode of reglages.json (on Series S, the picture size too).
#[tauri::command]
fn set_mode(app: State<'_, App>, mode: String) -> Res<()> {
    set_choice(app, "dlss_mode".into(), mode)
}

/// victory play's options in lanceur.json (« settings::CHOICES »: console, res_x, dlss_mode, fg_type, fg_x, fps_cap,
/// lumiere), each to one of its values.
#[tauri::command]
fn set_choice(app: State<'_, App>, name: String, value: String) -> Res<()> {
    let allowed = settings::CHOICES.iter().find(|(n, _)| *n == name).map(|(_, v)| *v).ok_or(format!("Unknown choice: {name}"))?;
    if !allowed.contains(&value.as_str()) {
        return Err(format!("{name}: unknown value {value}"));
    }
    let mut s = Settings::load(&app.paths);
    s.set(&name, value);
    s.save(&app.paths)
}

/// The options of Settings, in lanceur.json: « framegen » (frame generation), « clavier_lettres » (keys by their
/// printed letter) and « capture_souris » (the mouse captured by the game window).
#[tauri::command]
fn set_option(app: State<'_, App>, name: String, on: bool) -> Res<()> {
    if !["framegen", "clavier_lettres", "capture_souris", "pipelines_tous", "plein_ecran"].contains(&name.as_str()) {
        return Err(format!("Unknown option: {name}"));
    }
    let mut s = Settings::load(&app.paths);
    s.set(&name, on);
    s.save(&app.paths)
}

// ------------------------------------------------------------------ engines

/// The engine the game starts with (« moteur » in lanceur.json), one of reglages.json's « moteurs ».
#[tauri::command]
fn set_engine(app: State<'_, App>, id: String) -> Res<()> {
    let r = Reglages::load(&app.paths)?;
    if !r.moteurs.iter().any(|m| m.id == id) {
        return Err(format!("Unknown engine: {id}"));
    }
    let mut s = Settings::load(&app.paths);
    s.set("moteur", id);
    s.save(&app.paths)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct EngineUpdate {
    id: String,
    /// The newest commit of its repository's branch, and its date.
    latest: String,
    date: String,
    /// The engine shipped is built from that commit.
    up_to_date: bool,
    error: Option<String>,
}

/// A repository or branch name as GitHub writes them (nothing else goes into the request).
fn safe_name(s: &str) -> bool {
    !s.is_empty() && s.len() < 120 && s.chars().all(|c| c.is_ascii_alphanumeric() || "-_./".contains(c)) && !s.contains("..")
}

/// For each engine with a repository: its branch's newest commit on GitHub (public API, nothing about the PC sent),
/// against the commit it was built from.
#[tauri::command]
async fn engine_updates(handle: AppHandle) -> Res<Vec<EngineUpdate>> {
    tauri::async_runtime::spawn_blocking(move || {
        let app = handle.state::<App>();
        let r = Reglages::load(&app.paths)?;
        let mut out = Vec::new();
        for m in r.moteurs.iter().filter(|m| m.source.depot_id != 0 || !m.source.depot.is_empty()) {
            let src = &m.source;
            let branch = if src.branche.is_empty() { "HEAD" } else { src.branche.as_str() };
            let mut u = EngineUpdate { id: m.id.clone(), latest: String::new(), date: String::new(), up_to_date: false, error: None };
            let repo = if src.depot_id != 0 { format!("repositories/{}", src.depot_id) } else { format!("repos/{}", src.depot) };
            if (src.depot_id == 0 && !safe_name(&src.depot)) || !safe_name(branch) {
                u.error = Some("bad repository name".into());
                out.push(u);
                continue;
            }
            let script = format!(
                "$ProgressPreference='SilentlyContinue'; $c = Invoke-RestMethod -TimeoutSec 15 -Headers @{{'User-Agent'='VIctory-S-launcher'; 'Accept'='application/vnd.github+json'}} -Uri 'https://api.github.com/{}/commits/{}'; [string]$c.sha + ' ' + [string]$c.commit.committer.date",
                repo, branch
            );
            match sys::hidden("powershell.exe").args(["-NoProfile", "-NonInteractive", "-Command", &script]).output() {
                Ok(o) if o.status.success() => {
                    let text = String::from_utf8_lossy(&o.stdout).trim().to_string();
                    let mut it = text.split_whitespace();
                    u.latest = it.next().unwrap_or_default().to_string();
                    u.date = it.next().unwrap_or_default().to_string();
                    u.up_to_date = !src.commit.is_empty() && u.latest.starts_with(&src.commit);
                    if u.latest.is_empty() {
                        u.error = Some("no answer".into());
                    }
                }
                Ok(o) => u.error = Some(String::from_utf8_lossy(&o.stderr).lines().next().unwrap_or("error").to_string()),
                Err(e) => u.error = Some(e.to_string()),
            }
            out.push(u);
        }
        Ok(out)
    })
    .await
    .map_err(|e| e.to_string())?
}

// ------------------------------------------------------------------ language

/// The window's language from lanceur.json: "fr", else "en" (absent or unknown).
fn lang_of(s: &Settings) -> &'static str {
    if s.str("langue") == "fr" { "fr" } else { "en" }
}

/// « langue » in lanceur.json ("en" or "fr"); the other keys are kept.
#[tauri::command]
fn set_lang(app: State<'_, App>, lang: String) -> Res<()> {
    if lang != "en" && lang != "fr" {
        return Err(format!("Unknown language: {lang}"));
    }
    let mut s = Settings::load(&app.paths);
    s.set("langue", lang);
    s.save(&app.paths)
}

// ------------------------------------------------------------------ long tasks

fn build_spec(app: &App, kind: &str) -> Res<Spec> {
    let p = &app.paths;
    let s = Settings::load(p);
    let log = |name: &str| p.logs.join(name);
    let winget = |args: &[&str], name: &str| -> Res<Spec> {
        let w = sys::find_winget().ok_or(Msg::new("err.noWinget"))?;
        let mut cmd = Command::new(w);
        cmd.args(["install", "-e", "--accept-package-agreements", "--accept-source-agreements"]).args(args);
        Ok(Spec { kind: kind.into(), cmd, log: log(name), game: false, capture_dir: None })
    };
    let need_exe = || if p.exe.is_file() { Ok(()) } else { Err(String::from(Msg::new("err.notBuilt"))) };
    let need = |exe: &Path| if exe.is_file() { Ok(()) } else { Err(String::from(Msg::new("err.notBuilt"))) };
    let need_game = || match game_check(p, &s) {
        Some(c) if s.game_ok() && !c.complete => Err(c.problem_err()),
        _ if game_ready(p, &s) => Ok(()),
        _ => Err(String::from(Msg::new("err.noGame"))),
    };
    match kind {
        "rust" => winget(&["--id", "Rustlang.Rustup"], "installation_rust.txt"),
        "vs" => winget(
            &["--id", "Microsoft.VisualStudio.2022.BuildTools", "--override", "--quiet --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"],
            "installation_outils_cpp.txt",
        ),
        "build" if p.packaged => Err(Msg::new("err.alreadyIncluded").into()),
        "build" => {
            let cargo = sys::find_cargo().ok_or(Msg::new("err.noRust"))?;
            let mut cmd = Command::new(&cargo);
            cmd.args(["build", "--release", "--locked", "-p", "victory"]).current_dir(&p.root);
            if let Some(dir) = cargo.parent() {
                cmd.env("PATH", format!("{};{}", dir.display(), std::env::var("PATH").unwrap_or_default()));
            }
            // victory.exe must land in <dépôt>\target\release, where both launchers look for it.
            cmd.env_remove("CARGO_TARGET_DIR");
            Ok(Spec { kind: kind.into(), cmd, log: log("compilation.txt"), game: false, capture_dir: None })
        }
        // Neo's preparation, through victory play with the start's own settings (the translations depend on them):
        // the shaders of the game's folder, then the pipelines the games wrote down.
        // An engine of its own line: its own steps (« preparer »), or a line saying it prepares itself in the game.
        "shaders" | "warm" => {
            need_game()?;
            let r = Reglages::load(p)?;
            let plan = settings::plan(p, &r, &s, &hardware(app));
            need(&plan.exe)?;
            // Every pipeline the cache knows (hours on a 6-core PC), or those earlier games drew with (minutes).
            let what = if kind == "shaders" { "shaders" } else if s.bool("pipelines_tous") { "every-pipeline" } else { "pipelines" };
            let name = if kind == "shaders" { "shaders_traduction.txt" } else { "pipelines_warm.txt" };
            let mut cmd;
            match r.moteur(&s).filter(|m| m.style != "maison") {
                Some(m) => {
                    let step = m.preparer.iter().find(|st| st.quoi == what).or_else(|| {
                        (what == "every-pipeline").then(|| m.preparer.iter().find(|st| st.quoi == "pipelines")).flatten()
                    });
                    match step {
                        Some(st) => {
                            // The game's own switches first: they are part of the shader cache's key.
                            let mut env = m.commande.env.clone();
                            env.extend(st.env.clone());
                            let line = line_plan(p, &r, &s, m, &st.args, &env);
                            cmd = Command::new(&line.exe);
                            cmd.args(&line.args);
                            line.env.apply(&mut cmd);
                        }
                        None => {
                            cmd = sys::hidden("cmd.exe");
                            cmd.args(["/c", "echo", &format!("{}: nothing to prepare before the game, it prepares itself while playing.", m.nom)]);
                        }
                    }
                }
                None => {
                    cmd = Command::new(&plan.exe);
                    cmd.args(&plan.args).args(["--prepare", what, "--jobs"]).arg(r.shader_jobs().to_string());
                    plan.env.apply(&mut cmd);
                }
            }
            Ok(Spec { kind: kind.into(), cmd, log: log(name), game: false, capture_dir: None })
        }
        // NVIDIA's Streamline files for DLSS and frame generation (series-s/framegen.ps1: NVIDIA's release,
        // SHA-256 checked).
        "framegen" => {
            let r = Reglages::load(p)?;
            let script = p.root.join("series-s").join("framegen.ps1");
            let mut cmd = sys::hidden("powershell.exe");
            cmd.args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-File"]).arg(&script).arg("-Dest").arg(framegen_dir(p, &r));
            Ok(Spec { kind: kind.into(), cmd, log: log("framegen_fichiers.txt"), game: false, capture_dir: None })
        }
        // AMD's FSR 3 frame generation files, from AMD's GitHub (victory get-fsr), where victory play looks.
        "fsr" => {
            need_exe()?;
            let mut cmd = Command::new(&p.exe);
            cmd.arg("get-fsr");
            Ok(Spec { kind: kind.into(), cmd, log: log("fsr3_amd_fichiers.txt"), game: false, capture_dir: None })
        }
        "play" => {
            need_game()?;
            let r = Reglages::load(p)?;
            let (y, mo, d, h, mi, _) = sys::local_time();
            let log = log(&format!("partie_{y:04}-{mo:02}-{d:02}_{h:02}{mi:02}.log"));
            // cmd /c "victory.exe" play "<game>" <options> > log 2>&1 (as Sagouindupm.ps1).
            use std::os::windows::process::CommandExt;
            let plan = settings::plan(p, &r, &s, &hardware(app));
            need(&plan.exe)?;
            let line: Vec<String> = std::iter::once(plan.exe.display().to_string()).chain(plan.args.iter().cloned()).map(|a| quote_arg(&a)).collect();
            let mut cmd = Command::new("cmd.exe");
            cmd.raw_arg(format!("/c \"{} > \"{}\" 2>&1\"", line.join(" "), log.display())).current_dir(p.root.join("series-s"));
            plan.env.apply(&mut cmd);
            *app.last_game_log.lock().unwrap() = Some(log.clone());
            Ok(Spec { kind: kind.into(), cmd, log, game: true, capture_dir: Some(p.captures.clone()) })
        }
        _ => Err(format!("Unknown task: {kind}")),
    }
}

/// Runs a task to its end; its lines arrive as "job-line" events. Returns the exit code.
#[tauri::command]
async fn run_job(handle: AppHandle, kind: String) -> Res<i32> {
    let h = handle.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let app = h.state::<App>();
        let spec = build_spec(&app, &kind)?;
        let code = app.jobs.run(&h, spec)?;
        let p = &app.paths;
        let mut s = Settings::load(p);
        match kind.as_str() {
            "shaders" if code == 0 => {
                // A complete copy gives ~25 000 shaders; a handful means the copy is incomplete.
                let n = settings::shaders_count_from_log(&p.logs.join("shaders_traduction.txt"));
                let min = Reglages::load(p).map(|r| r.jeu.shaders_min).unwrap_or(0);
                if let Some(n) = n {
                    s.set(&engine_key(p, &s, "shaders_count"), n);
                }
                let ok = n.is_none_or(|n| n >= min);
                s.set(&engine_key(p, &s, "shaders_ready"), ok);
            }
            "warm" if code == 0 => {
                let n = s.int(&engine_key(p, &s, "parties"));
                s.set(&engine_key(p, &s, "pipelines_parties"), n);
                s.set(&engine_key(p, &s, "pipelines_when"), sys::unix_now());
            }
            "play" => {
                let n = s.int(&engine_key(p, &s, "parties")) + 1;
                s.set(&engine_key(p, &s, "parties"), n);
            }
            _ => return Ok(code),
        }
        s.save(p)?;
        Ok(code)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn stop_job(app: State<'_, App>) {
    app.jobs.stop();
}

// ------------------------------------------------------------------ small actions

/// "high": « High performance » (the plan before is kept in ancien_plan); "revert": back to it. Returns what was
/// done, for the window to say.
#[tauri::command]
async fn power(handle: AppHandle, action: String) -> Res<Msg> {
    tauri::async_runtime::spawn_blocking(move || {
        let app = handle.state::<App>();
        let mut s = Settings::load(&app.paths);
        if action == "revert" {
            let old = s.str("ancien_plan");
            if old.is_empty() || !sys::set_scheme(&old) {
                return Err(String::from(Msg::new("err.powerRevert")));
            }
            s.set("ancien_plan", "");
            s.save(&app.paths)?;
            return Ok(Msg::new("power.reverted"));
        }
        if sys::power_line() == "offline" {
            return Err(String::from(Msg::new("err.onBattery")));
        }
        let before = sys::active_scheme();
        if sys::set_scheme("SCHEME_MIN") {
            if !before.is_empty() && s.str("ancien_plan").is_empty() {
                s.set("ancien_plan", before);
                s.save(&app.paths)?;
            }
            return Ok(Msg::new("power.high"));
        }
        // Recent laptops (modern standby) only have Windows' slider.
        let _ = sys::shell_open("ms-settings:powersleep");
        Err(String::from(Msg::new("err.noHighPlan")))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn nvidia_panel() -> bool {
    tauri::async_runtime::spawn_blocking(sys::open_nvidia_panel).await.unwrap_or(false)
}

#[tauri::command]
fn confirm_nv_cache(app: State<'_, App>, ok: bool) -> Res<()> {
    let mut s = Settings::load(&app.paths);
    s.set("nv_cache_ok", ok);
    s.save(&app.paths)
}

#[tauri::command]
fn open(app: State<'_, App>, target: String) -> Res<()> {
    let p = &app.paths;
    let t = match target.as_str() {
        "logs" => p.logs.display().to_string(),
        "last_log" => {
            let log = last_game_log(&app).ok_or(Msg::new("err.noGameYet"))?;
            return Command::new("notepad.exe").arg(log).spawn().map(|_| ()).map_err(|e| e.to_string());
        }
        "game_dir" => Path::new(&Settings::load(p).str("game_exe")).parent().map(|d| d.display().to_string()).unwrap_or_default(),
        "perf_options" => std::env::var("SystemRoot").map(|r| format!(r"{r}\System32\SystemPropertiesPerformance.exe")).unwrap_or_default(),
        "power_settings" => "ms-settings:powersleep".into(),
        "streamline" => "https://github.com/NVIDIA-RTX/Streamline/releases".into(),
        "rustup" => "https://rustup.rs".into(),
        "build_tools" => "https://visualstudio.microsoft.com/visual-cpp-build-tools/".into(),
        "repo" => p.root.display().to_string(),
        "framegen" => {
            let dir = framegen_dir(p, &Reglages::load(p)?);
            let _ = std::fs::create_dir_all(&dir);
            dir.display().to_string()
        }
        "amd" => {
            let dir = Reglages::load(p)?.framegen.amd.dir();
            let _ = std::fs::create_dir_all(&dir);
            dir.display().to_string()
        }
        "captures" => {
            let _ = std::fs::create_dir_all(&p.captures);
            p.captures.display().to_string()
        }
        "docs" => "https://github.com/sagouindupm/Mandy#readme".into(),
        "license" => "https://github.com/sagouindupm/Mandy/blob/main/LICENSE".into(),
        "issues" => "https://github.com/sagouindupm/Mandy/issues".into(),
        "releases" => "https://github.com/sagouindupm/Mandy/releases".into(),
        "feedback" => return sys::open_url(&feedback_url(&app)),
        _ => return Err(format!("Unknown target: {target}")),
    };
    if t.is_empty() {
        return Err(Msg::new("err.nothingToOpen").into());
    }
    sys::shell_open(&t)
}

/// The player's screenshots, for the window's background (read through the asset protocol, never bundled).
#[tauri::command]
fn captures(app: State<'_, App>) -> Vec<String> {
    let mut found = sys::list_captures(&app.paths.captures);
    // A fresh install has no screenshots yet: the pictures shipped in `fonds`
    // beside VIctory S.exe are copied in once, so the window has a background
    // from the first start (the player's own screenshots join them later).
    if found.is_empty()
        && let Some(fonds) = std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.join("fonds")))
        && let Ok(rd) = std::fs::read_dir(&fonds)
    {
        let _ = std::fs::create_dir_all(&app.paths.captures);
        for p in rd.flatten().map(|e| e.path()) {
            if let Some(name) = p.file_name() {
                let _ = std::fs::copy(&p, app.paths.captures.join(name));
            }
        }
        found = sys::list_captures(&app.paths.captures);
    }
    found.into_iter().map(|p| p.display().to_string()).collect()
}

/// A screenshot of the running game now.
#[tauri::command]
async fn capture_now(handle: AppHandle) -> Res<String> {
    tauri::async_runtime::spawn_blocking(move || {
        let app = handle.state::<App>();
        sys::capture_game(&app.paths.captures).map(|p| p.display().to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Copies victory.exe's saves (VICTORY_DATA_DIR or %LOCALAPPDATA%\victory\data) to
/// %LOCALAPPDATA%\Sagouindupm\sauvegardes\<date>.
#[tauri::command]
async fn backup_saves(handle: AppHandle) -> Res<String> {
    tauri::async_runtime::spawn_blocking(move || {
        let app = handle.state::<App>();
        let data = paths::victory_dir("VICTORY_DATA_DIR", "data");
        if !data.is_dir() {
            return Err(String::from(Msg::new("err.noSaves")));
        }
        let (y, mo, d, h, mi, s) = sys::local_time();
        let dst = app.paths.home.join("sauvegardes").join(format!("{y:04}-{mo:02}-{d:02}_{h:02}{mi:02}{s:02}"));
        sys::copy_dir(&data, &dst).map_err(|e| e.to_string())?;
        Ok(dst.display().to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

// ------------------------------------------------------------------ feedback

/// The hardware profile as the player copies it into a feedback report (Settings, « Copy »): for developers, in
/// English whatever the window's language. The tiers and the changed variables say what the reasons say.
fn profile_text(p: &Profile, s: &Settings, r: &Reglages, dlss_ok: bool) -> String {
    let mode = choice(s, "dlss_mode");
    let mode = r
        .dlss
        .modes
        .iter()
        .find(|m| m.id == mode && dlss_ok && p.dlss)
        .map(|m| format!("DLSS {}", m.id))
        .unwrap_or_else(|| "no DLSS (the game's 720)".into());
    let console = if choice(s, "console") == "series-x" { "Series X" } else { "Series S" };
    let mut lines = vec![
        format!("Engine: VIctory S · {console} · {}", p.label),
        format!("Mode: {mode} · fps cap {} · light {}", choice(s, "fps_cap"), choice(s, "lumiere")),
    ];
    if s.bool("framegen") {
        lines.push(format!(
            "Frame generation: on ({} {}x; {})",
            choice(s, "fg_type"),
            choice(s, "fg_x"),
            if p.framegen.is_empty() { "not on this card" } else { p.framegen.as_str() }
        ));
    }
    if s.bool("clavier_lettres") {
        lines.push("Keyboard: by printed letter".into());
    }
    lines.extend(p.warnings.iter().map(|m| m.plain()).map(|w| format!("! {w}")));
    if !p.env.is_empty() {
        lines.push(format!("Changed: {}", p.env.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join(" ")));
    }
    lines.join("\n")
}

/// A command-line word for victory.exe (Windows' rules): quoted when it holds a space or is empty.
fn quote_arg(a: &str) -> String {
    if !a.is_empty() && !a.contains([' ', '\t', '"']) {
        return a.to_string();
    }
    format!("\"{}\"", a.replace('"', "\\\""))
}

/// Percent-encoding for a URL query (everything but the unreserved characters).
fn url_encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 3);
    for b in text.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// The feedback issue form (.github/ISSUE_TEMPLATE/feedback.yml), filled with this PC.
/// The player reads it and sends it himself on GitHub.
fn feedback_url(app: &App) -> String {
    let f = app.facts.lock().unwrap().clone();
    let hw = hardware_of(f.as_ref());
    let p = &app.paths;
    let s = Settings::load(p);
    // The values in English (for developers); « [feedback] » is the form's own title prefix.
    let gib = |b: f64| format!("{} GB", (b / (1u64 << 30) as f64).round());
    let mut q: Vec<(&str, String)> = vec![("template", "feedback.yml".into())];
    let gpu = f.as_ref().map(|f| f.gpu_name.clone()).unwrap_or_default();
    q.push(("title", format!("[feedback] {}", if gpu.is_empty() { "my setup".into() } else { profile::short_gpu(&gpu) })));
    if let Some(f) = &f {
        q.push(("gpu", f.gpu_name.clone()));
        if f.vram > 0.0 {
            q.push(("vram", gib(f.vram)));
        }
        q.push(("cpu", format!("{} ({} threads)", f.cpu_name, f.threads)));
        q.push(("windows", f.windows.clone()));
    }
    if hw.ram_bytes > 0 {
        q.push(("ram", gib(hw.ram_bytes as f64)));
    }
    q.push(("version", format!("VIctory S {VERSION} ({})", if p.packaged { "downloaded package" } else { "built from source" })));
    if let Ok(r) = Reglages::load(p) {
        let prof = settings::profile(&r, &hw);
        q.push(("profil", profile_text(&prof, &s, &r, r.dlss_dir_ok(&s.str("dlss_dir")))));
    }
    let query: Vec<String> = q.iter().filter(|(_, v)| !v.trim().is_empty()).map(|(k, v)| format!("{k}={}", url_encode(v))).collect();
    format!("https://github.com/sagouindupm/Mandy/issues/new?{}", query.join("&"))
}

// ------------------------------------------------------------------ --preview: the README's screenshots

#[tauri::command]
fn preview_mode(app: State<'_, App>) -> bool {
    app.preview.is_some()
}

/// Saves the window as it is now in the preview folder, as launcher-<name>.png.
#[tauri::command]
async fn preview_shot(handle: AppHandle, name: String) -> Res<String> {
    tauri::async_runtime::spawn_blocking(move || {
        let app = handle.state::<App>();
        let dir = app.preview.clone().ok_or("Not in --preview mode.")?;
        if name.is_empty() || !name.chars().all(|c| c.is_ascii_lowercase() || c == '-') {
            return Err(format!("Invalid name: {name}"));
        }
        let w = handle.get_webview_window("main").ok_or("No window.")?;
        let hwnd = w.hwnd().map_err(|e| e.to_string())?;
        let out = dir.join(format!("launcher-{name}.png"));
        sys::capture_window(hwnd.0 as isize, &out).map(|p| p.display().to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn preview_done(handle: AppHandle) {
    handle.exit(0);
}

// ------------------------------------------------------------------ --print-env

/// `--print-env <file>`: what the game would be started with, written to <file> (the command line, then the
/// variables). No window.
fn print_env(args: &[String]) -> Result<(), String> {
    let Some(file) = args.first() else { return Err("--print-env <file>".into()) };
    let paths = Paths::discover();
    let s = Settings::load(&paths);
    let r = Reglages::load(&paths)?;
    let hw = hardware_of(Some(&sys::facts()));
    let plan = settings::plan(&paths, &r, &s, &hw);
    let mut text = format!("{} {}\n", quote_arg(&plan.exe.display().to_string()), plan.args.iter().map(|a| quote_arg(a)).collect::<Vec<_>>().join(" "));
    for (k, v) in &plan.env.set {
        text.push_str(&format!("{k}={v}\n"));
    }
    std::fs::write(file, text).map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(i) = args.iter().position(|a| a == "--print-env") {
        if let Err(e) = print_env(&args[i + 1..]) {
            let _ = std::fs::write(std::env::temp_dir().join("sagouindupm-print-env.txt"), e);
        }
        return;
    }
    // --preview <dir>: an empty home of its own (no screenshot of the game in the background, no path of the
    // player's, nothing done yet), the window shown without taking the focus.
    let preview = args.iter().position(|a| a == "--preview").and_then(|i| args.get(i + 1)).map(PathBuf::from);
    if let Some(dir) = &preview {
        let home = std::env::temp_dir().join("victory-s-preview-home");
        let _ = std::fs::remove_dir_all(&home);
        let _ = std::fs::create_dir_all(dir);
        // SAFETY: nothing else runs yet, no thread reads the environment.
        unsafe { std::env::set_var("SAGOUINDUPM_HOME", &home) };
    }
    let focused = preview.is_none();
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(move |app| {
            // The window of tauri.conf.json, created here so --preview can leave the focus to the program in front.
            if let Some(conf) = app.config().app.windows.iter().find(|w| w.label == "main") {
                let w = tauri::WebviewWindowBuilder::from_config(app.handle(), conf)?.focused(focused).build()?;
                if let Ok(hwnd) = w.hwnd() {
                    sys::paint_title_bar(hwnd.0);
                }
            }
            Ok(())
        })
        .manage(App { paths: Paths::discover(), jobs: Jobs::default(), facts: Mutex::new(None), last_game_log: Mutex::new(None), preview })
        .invoke_handler(tauri::generate_handler![
            snapshot,
            facts,
            find_games,
            set_game,
            pick_game,
            pick_dlss,
            set_mode,
            set_choice,
            set_option,
            set_engine,
            engine_updates,
            set_lang,
            run_job,
            stop_job,
            power,
            nvidia_panel,
            confirm_nv_cache,
            open,
            captures,
            capture_now,
            backup_saves,
            preview_mode,
            preview_shot,
            preview_done
        ])
        .on_window_event(|window, event| {
            // Closing the launcher does not leave a translation or a build running in the background.
            if let tauri::WindowEvent::Destroyed = event
                && let Some(app) = window.try_state::<App>()
                && app.jobs.running().is_some_and(|k| k != "play")
            {
                app.jobs.stop();
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
