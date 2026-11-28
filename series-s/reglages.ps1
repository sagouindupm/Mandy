# Sagouindupm | VIctory (VIctory S on Neo): paths and lanceur.json of the console launcher Sagouindupm.ps1, and the
# command line of the Neo engine (victory play) from the player's choices. The settings themselves are in
# reglages.json, the single source, which the graphical launcher (launcher/) reads too; the engine's own built-in
# settings are in victory.exe (apps/victory/src/play.rs). The same computation as neo_plan_for in
# launcher/src-tauri/src/settings.rs.

$Root   = Split-Path -Parent $PSScriptRoot
# The downloaded version (scripts/package-release.ps1) has victory.exe in engine\; a repository, in target\release.
$Exe    = Join-Path $Root 'engine\victory.exe'
if (-not (Test-Path $Exe)) { $Exe = Join-Path $Root 'target\release\victory.exe' }
$Home_  = if ($env:SAGOUINDUPM_HOME) { $env:SAGOUINDUPM_HOME } else { Join-Path $env:LOCALAPPDATA 'Sagouindupm-NeoS' }
$Conf   = Join-Path $Home_ 'lanceur.json'
$Toml   = Join-Path $Home_ 'victory.toml'
$Logs   = Join-Path $Home_ 'journaux'
New-Item -ItemType Directory -Force $Home_, $Logs | Out-Null

$Reglages = Get-Content (Join-Path $PSScriptRoot 'reglages.json') -Raw -Encoding UTF8 | ConvertFrom-Json

# victory play's options kept in lanceur.json and the values each takes (the first is the default), as CHOICES in
# launcher/src-tauri/src/settings.rs.
$Choices = [ordered]@{
    console   = @('series-s', 'series-x')
    res_x     = @('1440', '1080to1440', '4k')
    dlss_mode = @('quality', 'dlaa', 'balanced', 'performance', 'off')
    fg_type   = @('auto', 'dlss', 'fsr')
    fg_x      = @('2', '3', '4', '5', '6')
    fps_cap   = @('1000', '120', '60', '30')
    lumiere   = @('0.8', '1', '0.5', 'off')
}

function Get-Settings {
    if (Test-Path $Conf) { return Get-Content $Conf -Raw | ConvertFrom-Json }
    [pscustomobject]@{ game_exe = ''; shaders_ready = $false; parties = 0 }
}
# Keys added after the first version: present even in an old lanceur.json.
function Complete-Settings($s) {
    $defaults = [ordered]@{ dlss_dir = ''; pipelines_parties = -1; nv_cache_ok = $false; ancien_plan = ''; framegen = $false; clavier_lettres = $false; capture_souris = $true }
    foreach ($k in $Choices.Keys) { $defaults[$k] = $Choices[$k][0] }
    foreach ($k in $defaults.Keys) {
        if (-not ($s.PSObject.Properties.Name -contains $k)) { $s | Add-Member -NotePropertyName $k -NotePropertyValue $defaults[$k] }
    }
    $s
}
function Save-Settings($s) { $s | ConvertTo-Json | Set-Content -Encoding utf8 $Conf }

# A choice of lanceur.json, its default when unknown (an older file's "ultra" DLSS mode is Neo's "performance").
function Get-Choice($s, [string]$Name) {
    $v = [string]$s.$Name
    if ($Name -eq 'dlss_mode' -and $v -eq 'ultra') { $v = 'performance' }
    if ($Choices[$Name] -contains $v) { $v } else { $Choices[$Name][0] }
}

# victory.toml: the game folder, read by victory.exe (VICTORY_CONFIG).
function Write-VictoryToml($s) {
    $dir = (Split-Path -Parent $s.game_exe) -replace "'", "''"
    "[paths]`ngame_dir = '$dir'`ntest_titles = []`n" | Set-Content -Encoding utf8 $Toml
    Save-Settings $s
}

# Total RAM in bytes (0 if unknown).
function Get-TotalRam {
    try { (Get-CimInstance Win32_ComputerSystem -ErrorAction Stop).TotalPhysicalMemory } catch { 0 }
}

# The graphics card's name: NVIDIA first, otherwise the first real one.
function Get-GpuName {
    $names = @(Get-CimInstance Win32_VideoController -ErrorAction SilentlyContinue | Where-Object { $_.Name -notmatch 'Basic Display|Remote|Virtual|Parsec|Meta Virtual' } | ForEach-Object { [string]$_.Name })
    $nv = $names | Where-Object { $_ -match 'NVIDIA' } | Select-Object -First 1
    if ($nv) { $nv } else { $names | Select-Object -First 1 }
}

# NVIDIA's Streamline files: the launcher's own folder when complete, else the one chosen (dlss_dir), else ''.
$FramegenDir = Join-Path $Home_ $Reglages.framegen.dossier
function Test-DlssDir([string]$Dir) { $Dir -and (Test-Path -LiteralPath (Join-Path $Dir $Reglages.dlss.fichier_requis)) }
function Get-StreamlineDir($s) {
    $own = Test-DlssDir $FramegenDir
    foreach ($f in $Reglages.framegen.fichiers_dlss) { if (-not (Test-Path -LiteralPath (Join-Path $FramegenDir $f))) { $own = $false } }
    if ($own) { return $FramegenDir }
    if (Test-DlssDir $s.dlss_dir) { return $s.dlss_dir }
    ''
}

# victory.exe's caches for this build (reglages.json, neo.cache), apart from other builds'.
function Get-CacheDir {
    if ($env:VICTORY_CACHE_DIR) { return $env:VICTORY_CACHE_DIR }
    Join-Path (Join-Path $env:LOCALAPPDATA 'victory') $Reglages.neo.cache
}

# victory play's arguments: the player's choices, then our switches with --set.
function Get-PlayArgs($s) {
    $a = @('play', $s.game_exe)
    if ((Get-Choice $s 'console') -eq 'series-s') { $a += '--series-s' }
    $a += @('--res', (Get-Choice $s 'res_x'))
    $gpu = [string](Get-GpuName)
    $rtx = (-not $gpu) -or ($gpu.ToUpper().Contains('RTX'))
    $mode = Get-Choice $s 'dlss_mode'
    $dlss = $rtx -and (Get-StreamlineDir $s) -and $mode -ne 'off'
    $a += @('--dlss', $(if ($dlss) { $mode } else { 'off' }))
    if ($dlss -and $s.framegen -eq $true) { $a += @('--framegen', (Get-Choice $s 'fg_x'), '--fg-type', (Get-Choice $s 'fg_type')) }
    $a += @('--fps', (Get-Choice $s 'fps_cap'))
    $sets = [ordered]@{}
    foreach ($g in $Reglages.groupes) { foreach ($p in $g.env.PSObject.Properties) { $sets[$p.Name] = [string]$p.Value } }
    $light = Get-Choice $s 'lumiere'
    $sets[$Reglages.neo.variable_lumiere] = $(if ($light -eq 'off') { '' } else { $light })
    $sets[$Reglages.neo.variable_souris] = $(if ($s.capture_souris -eq $false) { '' } else { '1' })
    if ($s.clavier_lettres -eq $true) { $sets[$Reglages.controles.variable_clavier] = [string]$Reglages.controles.valeur_lettres }
    $ram = Get-TotalRam
    if ($ram -gt 0 -and ($ram / 1GB) -lt [double]$Reglages.petite_ram.moins_de_go) {
        foreach ($p in $Reglages.petite_ram.env.PSObject.Properties) { $sets[$p.Name] = [string]$p.Value }
    }
    foreach ($k in $sets.Keys) { $a += @('--set', "$k=$($sets[$k])") }
    $a
}

# victory.exe's environment (in this process: the programs started afterwards inherit it).
function Set-GameEnv($s) {
    $sdk = Get-ChildItem 'C:\Program Files (x86)\Windows Kits\10\bin\*\x64\dxil.dll' -ErrorAction SilentlyContinue | Sort-Object FullName | Select-Object -Last 1
    if ($sdk -and -not ($env:PATH -like "$($sdk.DirectoryName);*")) { $env:PATH = "$($sdk.DirectoryName);$env:PATH" }
    $env:VICTORY_CONFIG = $Toml
    $env:VICTORY_CACHE_DIR = Get-CacheDir
    $sl = Get-StreamlineDir $s
    if ($sl) { $env:VICTORY_STREAMLINE_DIR = $sl } else { Remove-Item env:VICTORY_STREAMLINE_DIR -ErrorAction SilentlyContinue }
}

# Threads for the preparation: all logical cores but two (at least 2).
function Get-ShaderJobs { [Math]::Max([int]$Reglages.shaders.threads_min, [Environment]::ProcessorCount - [int]$Reglages.shaders.threads_laisses_libres) }

# ------------------------------------------------------------------ game copy
# "jeu" in reglages.json, the same check as the graphical launcher (GameRule::check in settings.rs): the exe with
# its archives next to it. Returns $null if the copy is complete, otherwise what is missing.
function Test-GameCopy([string]$ExePath) {
    $j = $Reglages.jeu
    $dir = Split-Path -Parent $ExePath
    $rpfs = @(Get-ChildItem -LiteralPath $dir -Filter '*.rpf' -File -ErrorAction SilentlyContinue)
    $names = @($rpfs | ForEach-Object { $_.Name.ToLower() })
    $sizeGb = ($rpfs | Measure-Object Length -Sum).Sum / 1GB
    $missing = @()
    if (-not (Test-Path -LiteralPath $ExePath -PathType Leaf)) { $missing += $j.exe }
    $missing += @($j.archives_requises | Where-Object { $names -notcontains $_.ToLower() })
    $what = @()
    if ($missing) { $what += "missing $($missing -join ', ')" }
    if ($rpfs.Count -lt [int]$j.archives_min) { $what += "$($rpfs.Count) .rpf archive$(if ($rpfs.Count -ne 1) { 's' }) out of at least $($j.archives_min)" }
    if ($sizeGb -lt [double]$j.taille_min_go) { $what += ("{0:N0} GB of archives out of at least {1} (a complete copy is ~130 GB)" -f $sizeGb, $j.taille_min_go) }
    if (-not $what) { return $null }
    "Incomplete game copy in ${dir}: $($what -join '; '). Keep the whole game copy in its own folder (for example C:\Games\GTA6), not loose in Downloads."
}

# Shaders put in the cache by a translation: its last line "N shaders in the cache, M do not translate".
function Get-ShadersCount($Lines) {
    $n = $null
    foreach ($l in $Lines) { if ("$l" -match '^\s*(\d+) shaders in the cache, \d+ do not translate') { $n = [int]$Matches[1] } }
    $n
}
