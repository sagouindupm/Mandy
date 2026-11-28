# Sagouindupm | VIctory (VIctory S on Neo): the console launcher, for advanced users (players use VIctory S.exe).
# 1. First launch: asks where the game is, writes the configuration.
# 2. [2] Prepares the shaders: Neo's victory play --prepare shaders, with the start's own settings (once).
# 3. [3] Builds the pipelines the games recorded: victory play --prepare pipelines (after a few games).
# 4. [1] Play: victory play with the choices below and Sagouindupm | VIctory's switches (series-s\reglages.json).
# Not 'Stop': under Windows PowerShell 5.1, every line the game writes to its error output becomes an error.
$ErrorActionPreference = 'Continue'
. (Join-Path $PSScriptRoot 'reglages.ps1')

function Show-Title {
    Clear-Host
    $Host.UI.RawUI.WindowTitle = 'Sagouindupm | VIctory'
    Write-Host ''
    Write-Host '   ###  Sagouindupm | VIctory  ###' -ForegroundColor Magenta
    Write-Host '   VIctory S on the Neo engine' -ForegroundColor DarkMagenta
    Write-Host ''
}

function Initialize-Game($s) {
    while (-not ($s.game_exe -and (Test-Path $s.game_exe) -and -not ($problem = Test-GameCopy $s.game_exe))) {
        if ($s.game_exe -and $problem) { Write-Host $problem -ForegroundColor Red; $problem = $null }
        Write-Host "Where is the game?" -ForegroundColor Yellow
        Write-Host "Drag here the game_scarlett_master.exe file of YOUR (complete) copy of the game, then Enter."
        $p = (Read-Host 'Path').Trim('"', ' ')
        if ($p -and (Test-Path $p) -and $p.EndsWith('.exe')) { $s.game_exe = $p } else { Write-Host 'File not found, try again.' -ForegroundColor Red }
    }
    Write-VictoryToml $s
}

# A choice among its values (reglages.ps1, $Choices), by number.
function Set-ChoiceAsked($s, [string]$Name, [string]$What) {
    $values = $Choices[$Name]
    for ($i = 0; $i -lt $values.Count; $i++) { Write-Host "  [$($i + 1)] $($values[$i])" }
    $k = (Read-Host "$What (now $(Get-Choice $s $Name))").Trim()
    if ($k -match '^\d+$' -and [int]$k -ge 1 -and [int]$k -le $values.Count) { $s.$Name = $values[[int]$k - 1]; Save-Settings $s }
}

function Get-NvidiaFiles {
    Write-Host "`nGetting NVIDIA's files (Streamline: DLSS and frame generation, ~70 MB) from NVIDIA..." -ForegroundColor Magenta
    & powershell.exe -NoProfile -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot 'framegen.ps1') -Dest $FramegenDir
    if ($LASTEXITCODE -ne 0) { Write-Host 'The files could not be fetched: DLSS stays off until they are there.' -ForegroundColor Red }
}

function Start-Game($s) {
    Set-GameEnv $s
    if (-not $s.shaders_ready) { Write-Host 'Shaders not prepared yet: the first minutes will be slow. Advice: [2] first.' -ForegroundColor Yellow }
    $log = Join-Path $Logs ("partie_{0:yyyy-MM-dd_HHmm}.log" -f (Get-Date))
    $line = (@($Exe) + (Get-PlayArgs $s) | ForEach-Object { if ($_ -match '[\s]' -or $_ -eq '') { "`"$_`"" } else { $_ } }) -join ' '
    Write-Host "`nLaunching... (log: $log)" -ForegroundColor Magenta
    # Through cmd: PowerShell 5.1 does not turn the log lines into errors.
    & cmd.exe /c "$line > `"$log`" 2>&1"
    $s.parties++; Save-Settings $s
    Write-Host "`nSession over (code $LASTEXITCODE)."
}

function Initialize-Shaders($s) {
    Set-GameEnv $s
    Write-Host "`nTranslating all the shaders with the engine's settings (minutes to half an hour, the PC will be busy)..." -ForegroundColor Magenta
    $args_ = @(Get-PlayArgs $s) + @('--prepare', 'shaders', '--jobs', (Get-ShaderJobs))
    $out = & $Exe @args_ | Tee-Object -FilePath (Join-Path $Logs 'shaders_traduction.txt')
    $code = $LASTEXITCODE
    $out | Select-Object -Last 3
    $n = Get-ShadersCount $out
    if ($code -ne 0) { Write-Host "The translation stopped (code $code), see $Logs." -ForegroundColor Red }
    elseif ($null -ne $n -and $n -lt [int]$Reglages.jeu.shaders_min) {
        $s.shaders_ready = $false; Save-Settings $s
        Write-Host "Only $n shaders translated: a complete copy of the game gives ~25,000. Check the game copy ([5])." -ForegroundColor Red
    }
    else { $s.shaders_ready = $true; Save-Settings $s; Write-Host "Shaders ready$(if ($null -ne $n) { " ($n)" })!" -ForegroundColor Green }
}

function Initialize-Pipelines($s) {
    Set-GameEnv $s
    Write-Host "`nBuilding the pipelines your games recorded (a few minutes)..." -ForegroundColor Magenta
    $args_ = @(Get-PlayArgs $s) + @('--prepare', 'pipelines', '--jobs', (Get-ShaderJobs))
    & $Exe @args_ | Tee-Object -FilePath (Join-Path $Logs 'pipelines_warm.txt') | Select-Object -Last 2
    if ($LASTEXITCODE -eq 0) { $s.pipelines_parties = $s.parties; Save-Settings $s; Write-Host 'Pipelines ready.' -ForegroundColor Green }
}

function Backup-Saves {
    $data = Join-Path $env:LOCALAPPDATA 'victory\data'
    if (-not (Test-Path $data)) { Write-Host 'No save found yet.'; return }
    $dst = Join-Path $Home_ ("sauvegardes\{0:yyyy-MM-dd_HHmmss}" -f (Get-Date))
    Copy-Item -Recurse $data $dst
    Write-Host "Saves copied to $dst" -ForegroundColor Green
}

if (-not (Test-Path $Exe)) {
    Show-Title
    Write-Host "victory.exe not found ($Exe). Build it first: cargo build --release --locked -p victory" -ForegroundColor Red
    Read-Host 'Enter to quit'; exit 1
}
$s = Complete-Settings (Get-Settings)
Show-Title
Initialize-Game $s
while ($true) {
    Show-Title
    $state = if ($s.shaders_ready) { 'ready' } else { 'not prepared yet' }
    $nv = if (Get-StreamlineDir $s) { 'there' } else { 'missing' }
    Write-Host "  Console: $(Get-Choice $s 'console')   |   DLSS: $(Get-Choice $s 'dlss_mode') (NVIDIA files $nv)   |   Cap: $(Get-Choice $s 'fps_cap')"
    Write-Host "  Frame generation: $(if ($s.framegen -eq $true) { "on, $(Get-Choice $s 'fg_type') $(Get-Choice $s 'fg_x')x" } else { 'off' })   |   Light: $(Get-Choice $s 'lumiere')   |   Mouse capture: $(if ($s.capture_souris -eq $false) { 'off' } else { 'on' })"
    Write-Host "  Shaders: $state   |   Sessions launched: $($s.parties)`n"
    Write-Host '  [1] Play'
    Write-Host '  [2] Prepare the shaders (once, recommended)'
    Write-Host '  [3] Build the pipelines your games recorded'
    Write-Host '  [4] Copy my saves to a safe place'
    Write-Host '  [5] Change the game location'
    Write-Host '  [6] Console profile      [7] DLSS mode (Series S: the picture size)'
    Write-Host "  [8] Get NVIDIA's files   [9] Frame generation on/off   [T] its type   [X] its multiplier"
    Write-Host '  [F] Frame-rate cap       [L] Light estimate            [M] Mouse capture on/off'
    Write-Host '  [Q] Quit'
    switch ((Read-Host "`nChoice").Trim().ToUpper()) {
        '1' { Start-Game $s; Read-Host 'Enter to go back to the menu' | Out-Null }
        '2' { Initialize-Shaders $s; Read-Host 'Enter to go back to the menu' | Out-Null }
        '3' { Initialize-Pipelines $s; Read-Host 'Enter to go back to the menu' | Out-Null }
        '4' { Backup-Saves; Read-Host 'Enter to go back to the menu' | Out-Null }
        '5' { $s.game_exe = ''; Initialize-Game $s }
        '6' { Set-ChoiceAsked $s 'console' 'Console' }
        '7' { Set-ChoiceAsked $s 'dlss_mode' 'DLSS mode' }
        '8' { Get-NvidiaFiles; Read-Host 'Enter to go back to the menu' | Out-Null }
        '9' { $s.framegen = -not ($s.framegen -eq $true); Save-Settings $s }
        'T' { Set-ChoiceAsked $s 'fg_type' 'Frame generation type' }
        'X' { Set-ChoiceAsked $s 'fg_x' 'Frames shown per rendered one' }
        'F' { Set-ChoiceAsked $s 'fps_cap' 'Frame-rate cap' }
        'L' { Set-ChoiceAsked $s 'lumiere' 'Light estimate' }
        'M' { $s.capture_souris = -not ($s.capture_souris -ne $false); Save-Settings $s }
        'Q' { exit 0 }
    }
}
