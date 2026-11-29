//! lanceur.json (the player's choices, shared with the console launcher) and series-s/reglages.json (the
//! settings of VIctory S on Neo, the one source also read by series-s/reglages.ps1). `neo_plan` turns them into
//! `victory play` and its options, as Start-Game in Sagouindupm.ps1 does.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::msg::Msg;
use crate::paths::Paths;
pub use crate::profile::LowRam;
use crate::profile::{Hardware, Materiel, Profile, put};

// ------------------------------------------------------------------ lanceur.json

/// lanceur.json as a JSON object: keys this launcher does not know are kept as they are.
pub struct Settings(pub Map<String, Value>);

/// Keys of lanceur.json, with their default when an older file lacks them (as Complete-Settings in reglages.ps1).
/// pipelines_when (this launcher only): Unix time of the last successful « victory warm --used ».
/// pipelines_liste: « nom:taille » of the shared list the last successful « warm --used » built (as the console).
/// pipelines_import (this launcher only): the list whose shader containers are in the cache (imported with
/// --shaders, or before a translation that kept them: pipelines_import_pending until it succeeds).
/// framegen: frame generation (off by default), with fg_type and fg_x.
/// clavier_lettres: keys read by their printed letter, not their place (« controles », off by default).
/// capture_souris: the mouse captured by the game window (on by default).
/// console, res_x, dlss_mode, fps_cap, lumiere: victory play's options (« CHOICES »; the first value by default).
fn defaults() -> [(&'static str, Value); 22] {
    [
        ("game_exe", json!("")),
        ("shaders_dir", json!("")),
        ("shaders_ready", json!(false)),
        ("parties", json!(0)),
        ("dlss_dir", json!("")),
        ("dlss_mode", json!("quality")),
        ("pipelines_parties", json!(-1)),
        ("nv_cache_ok", json!(false)),
        ("ancien_plan", json!("")),
        ("pipelines_liste", json!("")),
        ("pipelines_import", json!("")),
        ("pipelines_import_pending", json!("")),
        ("framegen", json!(false)),
        ("petite_vram", json!(false)),
        ("clavier_lettres", json!(false)),
        ("capture_souris", json!(true)),
        ("console", json!("series-s")),
        ("res_x", json!("1440")),
        ("fg_type", json!("auto")),
        ("fg_x", json!("2")),
        ("fps_cap", json!("1000")),
        ("lumiere", json!("0.8")),
    ]
}

impl Settings {
    pub fn load(paths: &Paths) -> Self {
        let mut map = std::fs::read(&paths.conf)
            .ok()
            .and_then(|b| serde_json::from_slice::<Value>(strip_bom(&b)).ok())
            .and_then(|v| match v {
                Value::Object(m) => Some(m),
                _ => None,
            })
            .unwrap_or_default();
        for (k, def) in defaults() {
            map.entry(k.to_string()).or_insert(def);
        }
        Settings(map)
    }

    /// Written in UTF-8 with a BOM, like Windows PowerShell's Set-Content -Encoding utf8 (which reads it back).
    pub fn save(&self, paths: &Paths) -> Result<(), String> {
        let text = serde_json::to_string_pretty(&Value::Object(self.0.clone())).map_err(|e| e.to_string())?;
        let mut bytes = vec![0xEF, 0xBB, 0xBF];
        bytes.extend_from_slice(text.replace('\n', "\r\n").as_bytes());
        bytes.extend_from_slice(b"\r\n");
        std::fs::write(&paths.conf, bytes).map_err(|e| format!("{}: {e}", paths.conf.display()))
    }

    pub fn str(&self, k: &str) -> String {
        match self.0.get(k) {
            Some(Value::String(s)) => s.clone(),
            _ => String::new(),
        }
    }
    pub fn int(&self, k: &str) -> i64 {
        match self.0.get(k) {
            Some(Value::Number(n)) => n.as_i64().or_else(|| n.as_f64().map(|f| f as i64)).unwrap_or(0),
            Some(Value::String(s)) => s.trim().parse().unwrap_or(0),
            _ => 0,
        }
    }
    pub fn bool(&self, k: &str) -> bool {
        matches!(self.0.get(k), Some(Value::Bool(true)))
    }
    pub fn set(&mut self, k: &str, v: impl Into<Value>) {
        self.0.insert(k.to_string(), v.into());
    }

    pub fn game_ok(&self) -> bool {
        let g = self.str("game_exe");
        !g.is_empty() && Path::new(&g).is_file()
    }
}

fn strip_bom(b: &[u8]) -> &[u8] {
    b.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(b)
}

/// victory.toml: the game's folder, read by victory.exe through VICTORY_CONFIG (as Write-VictoryToml).
pub fn write_victory_toml(paths: &Paths, game_exe: &str) -> Result<(), String> {
    let dir = Path::new(game_exe).parent().map(|p| p.display().to_string()).unwrap_or_default();
    // A TOML literal string cannot hold a quote: then a basic string, escaped.
    let value = if dir.contains('\'') {
        format!("\"{}\"", dir.replace('\\', "\\\\").replace('"', "\\\""))
    } else {
        format!("'{dir}'")
    };
    let mut bytes = vec![0xEF, 0xBB, 0xBF];
    bytes.extend_from_slice(format!("[paths]\ngame_dir = {value}\ntest_titles = []\n\r\n").as_bytes());
    std::fs::write(&paths.toml, bytes).map_err(|e| format!("{}: {e}", paths.toml.display()))
}

// ------------------------------------------------------------------ reglages.json

#[derive(Deserialize, Serialize, Clone)]
pub struct Group {
    /// For the window's English texts (« group.<id>.titre »); the French ones are titre and note.
    #[serde(default)]
    pub id: String,
    pub titre: String,
    pub note: String,
    pub env: Map<String, Value>,
}

#[derive(Deserialize, Serialize, Clone)]
pub struct DlssMode {
    pub id: String,
    pub nom: String,
    pub mesure: String,
}

#[derive(Deserialize, Clone)]
pub struct Dlss {
    pub note: String,
    pub fichier_requis: String,
    pub modes: Vec<DlssMode>,
}

#[derive(Deserialize, Clone)]
pub struct Shaders {
    pub threads_laisses_libres: usize,
    pub threads_min: usize,
}

/// « jeu » in reglages.json: what a complete copy of the game holds.
#[derive(Deserialize, Clone)]
pub struct GameRule {
    pub exe: String,
    pub archives_requises: Vec<String>,
    pub archives_min: usize,
    pub taille_min_go: f64,
    pub shaders_min: i64,
    pub conseil: String,
}

/// A copy of the game, checked: its archives beside the exe.
#[derive(Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct GameCheck {
    pub path: String,
    pub complete: bool,
    pub rpf_count: usize,
    pub size_gb: f64,
    /// What is missing, with the advice (None when complete): « game.incomplete », translated by the window.
    pub problem: Option<Msg>,
}

impl GameCheck {
    /// The problem as a command's error (empty when complete).
    pub fn problem_err(&self) -> String {
        self.problem.clone().map(String::from).unwrap_or_default()
    }

    /// The problem for developers and tests (`key(params)`).
    #[cfg(test)]
    pub fn problem_text(&self) -> String {
        self.problem.as_ref().map(|m| m.to_string()).unwrap_or_default()
    }
}

impl GameRule {
    /// Checks the folder of `exe` (only names and sizes are read, never the files themselves).
    pub fn check(&self, exe: &str) -> GameCheck {
        let mut c = GameCheck { path: exe.to_string(), ..Default::default() };
        let exe_path = Path::new(exe);
        let dir = exe_path.parent().unwrap_or(Path::new(""));
        let mut rpfs: Vec<String> = Vec::new();
        let mut size = 0u64;
        if let Ok(rd) = std::fs::read_dir(dir) {
            for e in rd.flatten() {
                let name = e.file_name().to_string_lossy().to_lowercase();
                if name.ends_with(".rpf") {
                    size += e.metadata().map(|m| m.len()).unwrap_or(0);
                    rpfs.push(name);
                }
            }
        }
        c.rpf_count = rpfs.len();
        c.size_gb = size as f64 / (1u64 << 30) as f64;
        let mut missing: Vec<String> = Vec::new();
        if !exe_path.is_file() {
            missing.push(self.exe.clone());
        }
        missing.extend(self.archives_requises.iter().filter(|a| !rpfs.contains(&a.to_lowercase())).cloned());
        let few = c.rpf_count < self.archives_min;
        let small = c.size_gb < self.taille_min_go;
        c.complete = missing.is_empty() && !few && !small;
        if !c.complete {
            let mut what = Vec::new();
            if !missing.is_empty() {
                what.push(Msg::new("game.missing").with("files", missing.join(", ")));
            }
            if few {
                what.push(Msg::new("game.fewArchives").with("count", c.rpf_count).with("min", self.archives_min));
            }
            if small {
                what.push(Msg::new("game.smallSize").with("size", format!("{:.0}", c.size_gb)).with("min", format!("{:.0}", self.taille_min_go)));
            }
            c.problem = Some(
                Msg::new("game.incomplete")
                    .with("dir", dir.display().to_string())
                    .with("what", what)
                    .with("advice", Msg::data("jeu.conseil", &self.conseil)),
            );
        }
        c
    }
}

/// The number of shaders a « victory shaders » run put in the cache, from its log: its last line
/// « N shaders in the cache, M do not translate, S s ».
pub fn shaders_count_from_log(log: &Path) -> Option<i64> {
    let text = std::fs::read_to_string(log).ok()?;
    text.lines().rev().find_map(|l| {
        let (n, rest) = l.trim().split_once(' ')?;
        rest.starts_with("shaders in the cache, ").then_some(())?;
        rest.contains("do not translate").then_some(())?;
        n.parse().ok()
    })
}

/// « framegen.amd »: AMD's FSR 3 frame generation files, fetched by `victory get-fsr`.
#[derive(Deserialize, Clone)]
pub struct Amd {
    pub dossier: String,
    pub fichiers: Vec<String>,
}

impl Amd {
    /// Where `victory get-fsr` puts them (%LOCALAPPDATA%\victory\amd-fidelityfx), where victory play looks.
    pub fn dir(&self) -> PathBuf {
        crate::paths::victory_home().join(&self.dossier)
    }

    pub fn files_ok(&self) -> bool {
        let dir = self.dir();
        self.fichiers.iter().all(|f| dir.join(f).is_file())
    }
}

/// « framegen » in reglages.json: frame generation (the player's choice), with DLSS on.
#[derive(Deserialize, Clone)]
pub struct Framegen {
    pub dossier: String,
    pub cartes_fsr3: Vec<String>,
    pub cartes_nvidia: Vec<String>,
    pub fichiers_requis: Vec<String>,
    pub fichiers_dlss: Vec<String>,
    pub amd: Amd,
}

impl Framegen {
    /// What frame generation needs (fichiers_requis) and `dir` lacks.
    pub fn missing(&self, dir: &Path) -> Vec<String> {
        self.fichiers_requis.iter().filter(|f| !dir.join(f).is_file()).cloned().collect()
    }

    /// "fsr3" (RTX 20/30: AMD's FSR 3), "nvidia" (RTX 40/50: DLSS Frame Generation) or "" for this card.
    pub fn kind(&self, gpu_name: &str) -> &'static str {
        crate::profile::framegen_kind(gpu_name, &self.cartes_fsr3, &self.cartes_nvidia)
    }
}

/// « controles » in reglages.json: the keyboard and mouse layout (documented there); the launcher sets the variable
/// that reads keys by their printed letter when the player asks (« clavier_lettres »).
#[derive(Deserialize, Clone)]
pub struct Controls {
    pub variable_clavier: String,
    pub valeur_lettres: String,
}

/// A Series S picture size and the DLSS mode that gives it (« neo.tailles_s »).
#[derive(Deserialize, Serialize, Clone)]
pub struct SeriesSSize {
    pub taille: String,
    pub dlss: String,
}

/// « neo » in reglages.json: how the Neo engine is started.
#[derive(Deserialize, Clone)]
pub struct Maison {
    /// victory.exe's caches for this build, under %LOCALAPPDATA%\victory.
    pub cache: String,
    pub variable_souris: String,
    pub variable_lumiere: String,
    pub tailles_s: Vec<SeriesSSize>,
}

/// « moteurs » in reglages.json: the engines the launcher can start. Each is a known build of a known repository,
/// compiled from its sources with our window (title, colours, nothing drawn over the picture); its folder beside
/// the launcher holds its victory.exe. The first is the default.
#[derive(Deserialize, Serialize, Clone)]
pub struct Moteur {
    pub id: String,
    pub nom: String,
    /// One line on what it is good at, in French and in English.
    #[serde(default)]
    pub resume: String,
    #[serde(default)]
    pub resume_en: String,
    /// "maison": victory play with the options of the Settings page; "commande": the engine's own start line.
    pub style: String,
    /// Its folder beside the launcher (victory.exe inside).
    pub dossier: String,
    /// Its caches under %LOCALAPPDATA%ictory, apart from the other engines'.
    pub cache: String,
    #[serde(default)]
    pub commande: Commande,
    /// Its preparation steps (« quoi »: shaders, pipelines, every-pipeline); none: it prepares itself in the game.
    #[serde(default)]
    pub preparer: Vec<Preparation>,
    #[serde(default)]
    pub source: Source,
}

/// A start line: victory.exe's arguments ({game}: the game's exe) and its environment.
#[derive(Deserialize, Serialize, Clone, Default)]
pub struct Commande {
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub env: Map<String, Value>,
}

#[derive(Deserialize, Serialize, Clone, Default)]
pub struct Preparation {
    pub quoi: String,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub env: Map<String, Value>,
}

/// Where an engine's sources are, and the commit it was built from (the update check compares it).
#[derive(Deserialize, Serialize, Clone, Default)]
pub struct Source {
    /// The repository by its GitHub number (api.github.com/repositories/<n>): no fork name in the package.
    #[serde(default)]
    pub depot_id: u64,
    #[serde(default)]
    pub depot: String,
    #[serde(default)]
    pub branche: String,
    #[serde(default)]
    pub commit: String,
    #[serde(default)]
    pub date: String,
}

#[derive(Deserialize, Clone)]
pub struct Reglages {
    pub profil: String,
    #[serde(default)]
    pub moteurs: Vec<Moteur>,
    pub jeu: GameRule,
    pub groupes: Vec<Group>,
    pub neo: Maison,
    pub petite_ram: LowRam,
    pub materiel: Materiel,
    pub dlss: Dlss,
    pub framegen: Framegen,
    pub controles: Controls,
    pub shaders: Shaders,
}

impl Reglages {
    pub fn load(paths: &Paths) -> Result<Self, String> {
        let b = std::fs::read(&paths.reglages).map_err(|e| format!("{}: {e}", paths.reglages.display()))?;
        serde_json::from_slice(strip_bom(&b)).map_err(|e| format!("{}: {e}", paths.reglages.display()))
    }

    pub fn dlss_dir_ok(&self, dir: &str) -> bool {
        !dir.is_empty() && Path::new(dir).join(&self.dlss.fichier_requis).is_file()
    }

    pub fn shader_jobs(&self) -> usize {
        let n = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
        n.saturating_sub(self.shaders.threads_laisses_libres).max(self.shaders.threads_min)
    }

    /// The engine chosen (« moteur » in lanceur.json), else the first.
    pub fn moteur(&self, s: &Settings) -> Option<&Moteur> {
        let id = s.str("moteur");
        self.moteurs.iter().find(|m| m.id == id).or(self.moteurs.first())
    }

    /// victory.exe's cache folder for the chosen engine (VICTORY_CACHE_DIR when inherited).
    pub fn cache_dir(&self, s: &Settings) -> PathBuf {
        match std::env::var_os("VICTORY_CACHE_DIR").filter(|v| !v.is_empty()) {
            Some(v) => PathBuf::from(v),
            None => crate::paths::victory_home().join(self.moteur(s).map(|m| m.cache.as_str()).unwrap_or(&self.neo.cache)),
        }
    }
}

fn value_str(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// What to change in the inherited environment for victory.exe.
#[derive(Default, Clone)]
pub struct EnvPlan {
    pub set: Vec<(String, String)>,
    pub remove: Vec<String>,
    pub path_prepend: Option<PathBuf>,
}

impl EnvPlan {
    pub fn apply(&self, cmd: &mut std::process::Command) {
        if let Some(dir) = &self.path_prepend {
            let path = std::env::var("PATH").unwrap_or_default();
            cmd.env("PATH", format!("{};{path}", dir.display()));
        }
        for (k, v) in &self.set {
            cmd.env(k, v);
        }
        for k in &self.remove {
            cmd.env_remove(k);
        }
    }
}

/// The newest Windows SDK folder with dxil.dll (as reglages.ps1: Sort-Object FullName, last).
fn dxil_dir() -> Option<PathBuf> {
    let base = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    let mut found: Vec<PathBuf> = std::fs::read_dir(base)
        .ok()?
        .flatten()
        .map(|e| e.path().join("x64"))
        .filter(|d| d.join("dxil.dll").is_file())
        .collect();
    found.sort_by_key(|d| d.join("dxil.dll").display().to_string().to_lowercase());
    found.pop()
}

/// The groups' variables (ours, over Neo's built-in settings), in the file's order.
pub fn base_env(r: &Reglages) -> Vec<(String, String)> {
    let mut set = Vec::new();
    for g in &r.groupes {
        for (k, v) in &g.env {
            put(&mut set, k, value_str(v));
        }
    }
    set
}

/// The profile of this PC as Neo uses it: the card (DLSS, frame generation, warnings) and the 24 GB rule. The
/// thread and card tiers of « materiel » are not applied with Neo (its built-in settings are the engine's).
pub fn profile(r: &Reglages, hw: &Hardware) -> Profile {
    let mut p = r.materiel.profile(hw, &base_env(r), &r.petite_ram);
    let small = hw.ram_bytes > 0 && (hw.ram_bytes as f64 / (1u64 << 30) as f64) < r.petite_ram.moins_de_go;
    p.env = if small { r.petite_ram.env.iter().map(|(k, v)| (k.clone(), value_str(v))).collect() } else { Vec::new() };
    p.reasons.retain(|m| m.key == "reason.vendor" || m.key == "reason.ram");
    for m in p.reasons.iter_mut().filter(|m| m.key == "reason.ram") {
        let part = if small {
            Msg::new("reason.ramSmall").with("gb", r.petite_ram.moins_de_go).with("env", crate::profile::env_list(&r.petite_ram.env))
        } else {
            Msg::new("reason.ramNothing")
        };
        *m = Msg::new("reason.ram").with("ram", crate::profile::go(hw.ram_bytes)).with("parts", vec![part]);
    }
    p.reasons.insert(0, Msg::new("reason.neo"));
    p.framegen = r.framegen.kind(&hw.gpu_name).to_string();
    p.low_vram_advised = false;
    p
}

/// Where the launcher fetches NVIDIA's files (%LOCALAPPDATA%\Sagouindupm-S2\framegen).
pub fn framegen_dir(paths: &Paths, r: &Reglages) -> PathBuf {
    paths.home.join(&r.framegen.dossier)
}

/// The folder with NVIDIA's Streamline files for DLSS and frame generation: the launcher's own when complete, else
/// the one the player chose (« dlss_dir »), else none.
pub fn streamline_dir(paths: &Paths, r: &Reglages, s: &Settings) -> Option<PathBuf> {
    let own = framegen_dir(paths, r);
    if r.dlss_dir_ok(&own.display().to_string()) && r.framegen.fichiers_dlss.iter().all(|f| own.join(f).is_file()) {
        return Some(own);
    }
    let chosen = s.str("dlss_dir");
    r.dlss_dir_ok(&chosen).then(|| PathBuf::from(chosen))
}

/// The choices of the Settings page, kept in lanceur.json, with the values each takes (the first is the default).
pub const CHOICES: &[(&str, &[&str])] = &[
    ("console", &["series-s", "series-x"]),
    ("res_x", &["1440", "1080to1440", "4k"]),
    ("dlss_mode", &["quality", "dlaa", "balanced", "performance", "off"]),
    ("fg_type", &["auto", "dlss", "fsr"]),
    ("fg_x", &["2", "3", "4", "5", "6"]),
    ("fps_cap", &["1000", "120", "60", "30"]),
    ("lumiere", &["0.8", "1", "0.5", "off"]),
];

/// The value of a choice in lanceur.json, its default when absent or unknown (an older lanceur.json's « ultra »
/// DLSS mode is Neo's « performance »).
pub fn choice(s: &Settings, name: &str) -> String {
    let allowed = CHOICES.iter().find(|(n, _)| *n == name).map(|(_, v)| *v).unwrap_or(&[]);
    let v = match s.0.get(name) {
        Some(Value::Number(n)) => n.to_string(),
        _ => s.str(name),
    };
    let v = if name == "dlss_mode" && v == "ultra" { "performance".to_string() } else { v };
    if allowed.contains(&v.as_str()) { v } else { allowed.first().map(|d| d.to_string()).unwrap_or_default() }
}

/// How victory.exe is started: `victory play` and its options, and the environment.
#[derive(Default, Clone)]
pub struct NeoPlan {
    /// The chosen engine's victory.exe.
    pub exe: PathBuf,
    /// "maison" (victory play and the Settings page's options) or "commande" (the engine's own line).
    pub style: String,
    pub args: Vec<String>,
    pub env: EnvPlan,
    /// DLSS runs (NVIDIA's files there, a mode asked), and frame generation with it.
    pub dlss_on: bool,
    pub framegen_on: bool,
    /// What the window shows as applied: the options and the switches given with --set.
    pub shown: Vec<(String, String)>,
}

/// victory play with the player's choices (lanceur.json) and ours (the groups, the keyboard, the mouse, the light),
/// as the game starts and as the preparation runs. `streamline`: NVIDIA's files, if there are.
pub fn neo_plan_for(r: &Reglages, s: &Settings, hw: &Hardware, game_exe: &str, streamline: Option<&Path>) -> NeoPlan {
    let mut plan = NeoPlan::default();
    let console = choice(s, "console");
    let series_s = console == "series-s";
    let mut args: Vec<String> = vec!["play".into(), game_exe.to_string()];
    if series_s {
        args.push("--series-s".into());
    }
    let res_x = choice(s, "res_x");
    args.extend(["--res".into(), res_x.clone()]);
    let rtx = profile(r, hw).dlss || hw.gpu_name.is_empty();
    let asked = choice(s, "dlss_mode");
    let dlss_on = rtx && streamline.is_some() && asked != "off";
    let dlss = if dlss_on { asked } else { "off".to_string() };
    args.extend(["--dlss".into(), dlss.clone()]);
    // Frame generation needs DLSS on (victory play turns it on only then).
    let framegen_on = dlss_on && s.bool("framegen");
    let (fg_type, fg_x) = (choice(s, "fg_type"), choice(s, "fg_x"));
    if framegen_on {
        args.extend(["--framegen".into(), fg_x.clone(), "--fg-type".into(), fg_type.clone()]);
    }
    let fps = choice(s, "fps_cap");
    args.extend(["--fps".into(), fps.clone()]);
    plan.shown.push(("console".into(), console.clone()));
    if series_s {
        let size = r.neo.tailles_s.iter().find(|t| t.dlss == dlss).map(|t| t.taille.clone()).unwrap_or_else(|| "720".into());
        plan.shown.push(("picture".into(), format!("{size} -> 1080")));
    } else {
        plan.shown.push(("res".into(), res_x));
    }
    plan.shown.push(("dlss".into(), dlss));
    plan.shown.push(("framegen".into(), if framegen_on { format!("{fg_x}x {fg_type}") } else { "off".into() }));
    plan.shown.push(("fps".into(), fps));
    // --set: our switches, then the player's.
    let mut sets = base_env(r);
    let light = choice(s, "lumiere");
    put(&mut sets, &r.neo.variable_lumiere, if light == "off" { String::new() } else { light });
    put(&mut sets, &r.neo.variable_souris, if s0_bool(s, "capture_souris", true) { "1".into() } else { String::new() });
    // Full screen from the start (F11 or Alt+Enter switches in game either way).
    if s.bool("plein_ecran") {
        put(&mut sets, "VICTORY_FULLSCREEN", "1".into());
    }
    if s.bool("clavier_lettres") {
        put(&mut sets, &r.controles.variable_clavier, r.controles.valeur_lettres.clone());
    }
    // Under 24 GB of RAM: the game's memory windows in the card's memory (« petite_ram »).
    if hw.ram_bytes > 0 && (hw.ram_bytes as f64 / (1u64 << 30) as f64) < r.petite_ram.moins_de_go {
        for (k, v) in &r.petite_ram.env {
            put(&mut sets, k, value_str(v));
        }
    }
    for (k, v) in &sets {
        args.extend(["--set".into(), format!("{k}={v}")]);
        plan.shown.push((k.clone(), if v.is_empty() { "-".into() } else { v.clone() }));
    }
    plan.args = args;
    plan.dlss_on = dlss_on;
    plan.framegen_on = framegen_on;
    plan
}

/// A boolean of lanceur.json with its default when absent.
fn s0_bool(s: &Settings, k: &str, default: bool) -> bool {
    match s.0.get(k) {
        Some(Value::Bool(b)) => *b,
        _ => default,
    }
}

/// neo_plan_for with this PC's files: the game folder (VICTORY_CONFIG), this build's caches (VICTORY_CACHE_DIR),
/// NVIDIA's files (VICTORY_STREAMLINE_DIR) and the Windows SDK folder in PATH.
pub fn neo_plan(paths: &Paths, r: &Reglages, s: &Settings, hw: &Hardware) -> NeoPlan {
    let streamline = streamline_dir(paths, r, s);
    let mut plan = neo_plan_for(r, s, hw, &s.str("game_exe"), streamline.as_deref());
    let mut env = EnvPlan::default();
    env.set.push(("VICTORY_CONFIG".into(), paths.toml.display().to_string()));
    env.set.push(("VICTORY_CACHE_DIR".into(), r.cache_dir(s).display().to_string()));
    match &streamline {
        Some(dir) => env.set.push(("VICTORY_STREAMLINE_DIR".into(), dir.display().to_string())),
        None => env.remove.push("VICTORY_STREAMLINE_DIR".into()),
    }
    if let Some(dir) = dxil_dir() {
        let path = std::env::var("PATH").unwrap_or_default();
        if !path.starts_with(&format!("{};", dir.display())) {
            env.path_prepend = Some(dir);
        }
    }
    plan.env = env;
    plan.exe = paths.exe.clone();
    plan.style = "maison".into();
    plan
}

/// The chosen engine's victory.exe: its folder beside the launcher; for « maison », the repository's own build
/// when that folder has none (a checkout).
pub fn engine_exe(paths: &Paths, m: Option<&Moteur>) -> PathBuf {
    match m {
        Some(m) => {
            let exe = paths.root.join(&m.dossier).join("victory.exe");
            if !exe.is_file() && m.style == "maison" { paths.exe.clone() } else { exe }
        }
        None => paths.exe.clone(),
    }
}

/// How the chosen engine starts: « maison » as neo_plan, « commande » with its own line, the game folder
/// (VICTORY_CONFIG) and its caches (VICTORY_CACHE_DIR).
pub fn plan(paths: &Paths, r: &Reglages, s: &Settings, hw: &Hardware) -> NeoPlan {
    let m = r.moteur(s);
    let mut plan = match m {
        Some(m) if m.style != "maison" => line_plan(paths, r, s, m, &m.commande.args, &m.commande.env),
        _ => {
            let mut plan = neo_plan(paths, r, s, hw);
            // A house-style engine of another build: its own extra arguments and switches after ours.
            if let Some(m) = m {
                plan.args.extend(m.commande.args.iter().cloned());
                for (k, v) in &m.commande.env {
                    let v = value_str(v);
                    plan.args.extend(["--set".into(), format!("{k}={v}")]);
                    plan.shown.push((k.clone(), if v.is_empty() { "-".into() } else { v }));
                }
            }
            plan
        }
    };
    plan.exe = engine_exe(paths, m);
    plan
}

/// A « commande » engine's line (its start, or one of its preparation steps).
pub fn line_plan(paths: &Paths, r: &Reglages, s: &Settings, m: &Moteur, args: &[String], env: &Map<String, Value>) -> NeoPlan {
    let game = s.str("game_exe");
    let mut plan = NeoPlan { exe: engine_exe(paths, Some(m)), style: m.style.clone(), ..Default::default() };
    let game_dir = Path::new(&game).parent().map(|d| d.display().to_string()).unwrap_or_default();
    plan.args = args.iter().map(|a| a.replace("{game_dir}", &game_dir).replace("{game}", &game)).collect();
    let mut e = EnvPlan::default();
    e.set.push(("VICTORY_CONFIG".into(), paths.toml.display().to_string()));
    e.set.push(("VICTORY_CACHE_DIR".into(), r.cache_dir(s).display().to_string()));
    plan.shown.push(("moteur".into(), m.nom.clone()));
    for (k, v) in env {
        let v = value_str(v);
        plan.shown.push((k.clone(), if v.is_empty() { "-".into() } else { v.clone() }));
        if v.is_empty() { e.remove.push(k.clone()) } else { e.set.push((k.clone(), v)) }
    }
    if let Some(dir) = dxil_dir() {
        let path = std::env::var("PATH").unwrap_or_default();
        if !path.starts_with(&format!("{};", dir.display())) {
            e.path_prepend = Some(dir);
        }
    }
    plan.env = e;
    plan
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder of empty files with the names of a copy of the game (synthetic: no game data).
    fn copy_with(names: &[&str]) -> tempdir::Dir {
        let d = tempdir::Dir::new();
        for n in names {
            std::fs::write(d.0.join(n), b"").unwrap();
        }
        d
    }

    mod tempdir {
        pub struct Dir(pub std::path::PathBuf);
        impl Dir {
            pub fn new() -> Self {
                use std::sync::atomic::{AtomicU32, Ordering};
                static N: AtomicU32 = AtomicU32::new(0);
                let p = std::env::temp_dir().join(format!("victory-s-test-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
                std::fs::create_dir_all(&p).unwrap();
                Dir(p)
            }
        }
        impl Drop for Dir {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
    }

    fn rule() -> GameRule {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../series-s/reglages.json");
        let b = std::fs::read(path).unwrap();
        let r: Reglages = serde_json::from_slice(b.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(&b)).unwrap();
        // Empty files here: the size rule is left out of this test.
        GameRule { taille_min_go: 0.0, ..r.jeu }
    }

    #[test]
    fn complete_copy_of_the_game() {
        let names = [
            "game_scarlett_master.exe", "anim.rpf", "appdata0.rpf", "audio.rpf", "common.rpf", "data.rpf", "levels.rpf",
            "movies.rpf", "navmeshes.rpf", "packs.rpf", "script.rpf", "shaders.rpf", "textures.rpf",
        ];
        let d = copy_with(&names);
        let c = rule().check(&d.0.join("game_scarlett_master.exe").display().to_string());
        assert!(c.complete, "{}", c.problem_text());
        assert!(c.problem.is_none());
        assert_eq!(c.rpf_count, 12);
    }

    #[test]
    fn exe_alone_is_incomplete() {
        let d = copy_with(&["game_scarlett_master.exe", "common.rpf"]);
        let c = rule().check(&d.0.join("game_scarlett_master.exe").display().to_string());
        assert!(!c.complete);
        // The message for the window (« game.incomplete », translated there), with reglages.json's advice.
        let p = c.problem_text();
        assert!(p.starts_with("game.incomplete("), "{p}");
        assert!(p.contains("shaders.rpf") && p.contains("levels.rpf"), "{p}");
        assert!(p.contains("game.fewArchives(count=1, min=8)"), "{p}");
        assert!(p.contains("pas en vrac dans Téléchargements"), "{p}");
        assert!(c.problem_err().starts_with(r#"{"key":"game.incomplete","#), "{}", c.problem_err());
        // And the size rule of reglages.json: empty archives are far from a complete copy.
        let mut r = rule();
        r.taille_min_go = 50.0;
        let names = ["game_scarlett_master.exe", "a.rpf", "b.rpf", "c.rpf", "d.rpf", "e.rpf", "f.rpf", "levels.rpf", "shaders.rpf"];
        let d = copy_with(&names);
        let c = r.check(&d.0.join("game_scarlett_master.exe").display().to_string());
        assert!(!c.complete && c.problem_text().contains("game.smallSize("), "{}", c.problem_text());
    }

    #[test]
    fn shaders_count_in_the_log() {
        let d = tempdir::Dir::new();
        let log = d.0.join("shaders_traduction.txt");
        std::fs::write(&log, "1000 shaders in the cache, 12 s\n25312 shaders in the cache, 41 do not translate, 1210 s\n      41  unsupported  (e.g. 0011)\n").unwrap();
        assert_eq!(shaders_count_from_log(&log), Some(25312));
        std::fs::write(&log, "1000 shaders in the cache, 12 s\n").unwrap();
        assert_eq!(shaders_count_from_log(&log), None);
    }

    #[test]
    fn victory_play_with_the_players_choices() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../series-s/reglages.json");
        let b = std::fs::read(path).unwrap();
        let r: Reglages = serde_json::from_slice(b.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(&b)).unwrap();
        let mut s = Settings(Map::new());
        for (k, v) in defaults() {
            s.0.insert(k.to_string(), v);
        }
        let hw = Hardware { ram_bytes: 32 << 30, vram_bytes: 8 << 30, threads: 12, gpu_name: "NVIDIA GeForce RTX 3050".into(), avx2: Some(true) };
        let sl = Path::new(r"C:\sl");
        let p = neo_plan_for(&r, &s, &hw, r"D:\g\game_scarlett_master.exe", Some(sl));
        let line = p.args.join(" ");
        assert!(line.starts_with(r"play D:\g\game_scarlett_master.exe --series-s --res 1440 --dlss quality --fps 1000"), "{line}");
        for set in ["VICTORY_SECTION_MB=2", "VICTORY_NAN_SCRUB=1", "VICTORY_GPU_RO_SKIP=1", "VICTORY_AMBIENT=0.8", "VICTORY_MOUSE_CAPTURE=1"] {
            assert!(line.contains(&format!("--set {set}")), "{set}: {line}");
        }
        assert!(!line.contains("--framegen") && !line.contains("WINDOWS_BAR"), "{line}");
        // Frame generation, Series X, the light off, keys by letter, 16 GB of RAM.
        s.set("framegen", true);
        s.set("fg_x", "3");
        s.set("fg_type", "fsr");
        s.set("console", "series-x");
        s.set("res_x", "4k");
        s.set("lumiere", "off");
        s.set("clavier_lettres", true);
        s.set("dlss_mode", "ultra");
        let small = Hardware { ram_bytes: 16 << 30, ..hw.clone() };
        let line = neo_plan_for(&r, &s, &small, "g.exe", Some(sl)).args.join(" ");
        assert!(line.starts_with("play g.exe --res 4k --dlss performance --framegen 3 --fg-type fsr --fps 1000"), "{line}");
        assert!(line.contains("--set VICTORY_AMBIENT= ") && line.contains("--set VICTORY_KEYBOARD=letters"), "{line}");
        assert!(line.contains("--set VICTORY_WINDOWS_BAR_MB=3072"), "{line}");
        // Without NVIDIA's files: no DLSS, so no frame generation.
        let line = neo_plan_for(&r, &s, &hw, "g.exe", None).args.join(" ");
        assert!(line.contains("--dlss off") && !line.contains("--framegen"), "{line}");
    }
}
