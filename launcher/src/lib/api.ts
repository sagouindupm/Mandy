// The calls to the Rust side (launcher/src-tauri/src/lib.rs) and the shapes it returns.
import { invoke } from "@tauri-apps/api/core"

import type { Key } from "@/i18n/en"
import type { Msg } from "@/i18n"

export type Settings = {
  gameExe: string
  shadersDir: string
  shadersReady: boolean
  parties: number
  dlssDir: string
  dlssMode: string
  pipelinesParties: number
  pipelinesWhen: number | null
  nvCacheOk: boolean
  ancienPlan: string
  /** « nom:taille » of the shared list the last « warm --used » built, and of the one whose shaders are cached. */
  pipelinesListe: string
  pipelinesImport: string
  /** The window's language (« langue » in lanceur.json, "en" when absent). */
  langue: "en" | "fr"
  /** Frame generation (« framegen », off by default), its type and its multiplier. */
  framegen: boolean
  fgType: "auto" | "dlss" | "fsr"
  fgX: string
  /** Keys by their printed letter (off by default) and the mouse captured by the game window (on by default). */
  clavierLettres: boolean
  captureSouris: boolean
  /** The game window fills the screen from the start (« plein_ecran », off by default). */
  pleinEcran: boolean
  /** victory play's options (lanceur.json): the console profile, the Series X picture, the cap, the light. */
  console: "series-s" | "series-x"
  resX: "1440" | "1080to1440" | "4k"
  fpsCap: string
  lumiere: string
  /** The engine chosen (« moteur », the first when empty) and every pipeline prepared (« pipelines_tous »). */
  moteur: string
  pipelinesTous: boolean
}

/** An engine the launcher can start (« moteurs » in series-s/reglages.json). */
export type Moteur = {
  id: string
  nom: string
  resume: string
  resume_en: string
  /** "maison": victory play with the Settings page's options; "commande": the engine's own line. */
  style: string
  dossier: string
  cache: string
  commande: { args: string[]; env: Record<string, string> }
  source: { depot_id: number; depot: string; branche: string; commit: string; date: string }
}

export type EngineUpdate = { id: string; latest: string; date: string; upToDate: boolean; error: string | null }

/** Frame generation on this PC (« framegen » in series-s/reglages.json). */
export type Framegen = {
  /** "fsr3" (RTX 20/30: AMD's FSR 3), "nvidia" (RTX 40/50: DLSS Frame Generation) or "" (not offered). */
  kind: "fsr3" | "nvidia" | ""
  /** The launcher's folder for NVIDIA's files and what it still lacks (the "framegen" task fetches them). */
  dir: string
  filesOk: boolean
  missing: string[]
  /** AMD's FSR 3 files (the "fsr" task, victory get-fsr) and their folder. */
  amdOk: boolean
  amdDir: string
}

/** A Series S picture size and the DLSS mode that gives it. */
export type SeriesSSize = { taille: string; dlss: string }

/** nom, mesure, titre, note: French texts of reglages.json, shown through i18n's data() (English by id). */
export type DlssMode = { id: string; nom: string; mesure: string }
export type Group = { id: string; titre: string; note: string; env: [string, string][] }

/** The hardware profile of this PC (series-s/reglages.json, « materiel »; launcher/src-tauri/src/profile.rs). */
export type HardwareProfile = {
  /** In English, for feedback reports; the window builds its own from gpu, vramGb, threads and ramGb. */
  label: string
  /** The card's short name, empty when unknown; zero when unknown. */
  gpu: string
  vramGb: number
  threads: number
  ramGb: number
  vendor: string
  vendorName: string
  reasons: Msg[]
  warnings: Msg[]
  tips: Msg[]
  env: [string, string][]
  dlss: boolean
  shadersNvidia: boolean
  /** Frame generation on this card ("fsr3", "nvidia" or ""), and the low video memory mode advised for it. */
  framegen: string
  lowVramAdvised: boolean
  /** The graphics card is not checked yet. */
  pending: boolean
  /** What the player copies into a feedback report. */
  text: string
}

/** A copy of the game, checked against « jeu » in series-s/reglages.json. */
export type GameCheck = {
  path: string
  complete: boolean
  rpfCount: number
  sizeGb: number
  /** What is missing (null when complete). */
  problem: Msg | null
}

export type Snapshot = {
  root: string
  exePath: string
  /** The downloaded package: victory.exe is included. */
  packaged: boolean
  version: string
  hardware: HardwareProfile | null
  exeBuilt: number | null
  reglagesError: string | null
  settings: Settings
  /** The game is set and its copy complete. */
  gameOk: boolean
  gameCheck: GameCheck | null
  /** Shaders in the cache after the last translation (null: unknown), and the least a complete copy gives. */
  shadersCount: number | null
  shadersMin: number
  /** NVIDIA's Streamline files for DLSS are there, and where. */
  dlssOk: boolean
  streamlineDir: string
  dlssMissing: string[]
  ramBytes: number
  powerLine: "online" | "offline" | "unknown"
  lastLog: string | null
  logsDir: string
  profil: string
  groups: Group[]
  lowRamNote: string
  lowRamBelowGb: number
  lowRamEnv: [string, string][]
  dlssNote: string
  dlssModes: DlssMode[]
  framegen: Framegen | null
  sizesS: SeriesSSize[]
  /** What victory play gets: its options and the switches given with --set; and the command line. */
  applied: [string, string][]
  playLine: string
  running: string | null
  warmDone: boolean
  cacheDir: string
  cacheInherited: boolean
  moteurs: Moteur[]
  moteur: Moteur | null
}

export type Facts = {
  cargo: string
  winget: string
  vcTools: string
  winSdk: boolean
  autoPagefile: boolean | null
  gpuName: string
  nvidia: boolean
  vram: number
  cpuName: string
  threads: number
  avx2: boolean
  windows: string
  bar1Mb: number
  schemeGuid: string
  schemeName: string
  schemeGood: boolean
  battery: boolean
  dxCache: number
}

/** The on/off options of Settings, in lanceur.json. */
export type OptionName = "framegen" | "clavier_lettres" | "capture_souris" | "pipelines_tous" | "plein_ecran"

/** victory play's options in lanceur.json, each one of a few values (launcher/src-tauri/src/settings.rs, CHOICES). */
export type ChoiceName = "console" | "res_x" | "dlss_mode" | "fg_type" | "fg_x" | "fps_cap" | "lumiere"

export type JobKind = "rust" | "vs" | "build" | "shaders" | "warm" | "framegen" | "fsr" | "play"

/** The tasks' titles (i18n keys). */
export const JOB_KEYS: Record<JobKind, Key> = {
  rust: "job.rust",
  vs: "job.vs",
  build: "job.build",
  shaders: "job.shaders",
  warm: "job.warm",
  framegen: "job.framegen",
  fsr: "job.fsr",
  play: "job.play",
}

export const api = {
  snapshot: () => invoke<Snapshot>("snapshot"),
  facts: () => invoke<Facts>("facts"),
  findGames: () => invoke<GameCheck[]>("find_games"),
  setGame: (path: string) => invoke<void>("set_game", { path }),
  /** title and filter: the file dialog's texts, in the window's language. */
  pickGame: (title: string, filter: string) => invoke<string | null>("pick_game", { title, filter }),
  pickDlss: (title: string) => invoke<string | null>("pick_dlss", { title }),
  setMode: (mode: string) => invoke<void>("set_mode", { mode }),
  setOption: (name: OptionName, on: boolean) => invoke<void>("set_option", { name, on }),
  setChoice: (name: ChoiceName, value: string) => invoke<void>("set_choice", { name, value }),
  setLang: (lang: "en" | "fr") => invoke<void>("set_lang", { lang }),
  setEngine: (id: string) => invoke<void>("set_engine", { id }),
  engineUpdates: () => invoke<EngineUpdate[]>("engine_updates"),
  runJob: (kind: JobKind) => invoke<number>("run_job", { kind }),
  stopJob: () => invoke<void>("stop_job"),
  power: (action: "high" | "revert") => invoke<Msg>("power", { action }),
  nvidiaPanel: () => invoke<boolean>("nvidia_panel"),
  confirmNvCache: (ok: boolean) => invoke<void>("confirm_nv_cache", { ok }),
  open: (target: string) => invoke<void>("open", { target }),
  backupSaves: () => invoke<string>("backup_saves"),
  captures: () => invoke<string[]>("captures"),
  captureNow: () => invoke<string>("capture_now"),
  previewMode: () => invoke<boolean>("preview_mode"),
  previewShot: (name: string) => invoke<string>("preview_shot", { name }),
  previewDone: () => invoke<void>("preview_done"),
}

export const GB = 1024 ** 3

/// "NVIDIA GeForce RTX 3050" -> "RTX 3050" for the header.
export function shortGpu(name: string): string {
  return name.replace(/^(NVIDIA|AMD|Intel\(R\))\s+/i, "").replace(/^GeForce\s+/i, "").replace(/^Radeon\s+/i, "Radeon ").trim()
}
