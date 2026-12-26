# 入力なしで測れる品質のシナリオ（docs/quality.md の QAS-2-1・QAS-2-2・QAS-3-2・QAS-4-2）を Windows で測る。
# キー・クリック・マウス移動は送らない。release の exe を一時フォルダに複製して起動し、放置して測り、止めて消す。
#
#   nix develop -c cargo build --release
#   pwsh.exe -NoProfile -ExecutionPolicy Bypass -File "$(wslpath -w tools/measure-idle.ps1)" -Exe "$(wslpath -w target/x86_64-pc-windows-gnu/release/jockey.exe)"
#
# 出力は WSL の端末で文字化けしないよう ASCII にする。
param(
    [Parameter(Mandatory)] [string] $Exe,
    [int] $SettleSeconds = 5,
    [int] $IdleSeconds = 60
)
$ErrorActionPreference = 'Stop'

# 常駐中の JocKey があると、起動したものが 2 つ目になり、常駐中の方の設定ウィンドウを開いてしまう（APP-R-4）
if (Get-Process jockey -ErrorAction SilentlyContinue) {
    Write-Output 'ABORT: jockey is already running. Exit it first.'
    exit 2
}

# NFR-4 の確かめ：JocKey が作りうる名前の入れ物（設定・一時・スタートアップ・レジストリ）を前後で比べる
function Get-Traces {
    $places = @($env:APPDATA, $env:LOCALAPPDATA, $env:TEMP, [Environment]::GetFolderPath('Startup'), $env:USERPROFILE)
    $files = foreach ($place in $places) {
        Get-ChildItem -LiteralPath $place -Force -ErrorAction SilentlyContinue |
            Where-Object { $_.Name -like '*jockey*' -and $_.FullName -notlike "$work*" } |
            ForEach-Object { $_.FullName }
    }
    $keys = Get-ChildItem 'HKCU:\Software' -ErrorAction SilentlyContinue |
        Where-Object { $_.PSChildName -like '*jockey*' } | ForEach-Object { $_.Name }
    $run = (Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' -ErrorAction SilentlyContinue).PSObject.Properties |
        Where-Object { $_.Name -like '*jockey*' -or "$($_.Value)" -like '*jockey*' } | ForEach-Object { "Run:$($_.Name)" }
    @($files) + @($keys) + @($run) | Where-Object { $_ }
}

# スレッドごとのコンテキストスイッチの累計（言語によらない WMI の生の値）。スレッド ID から累計への表
function Get-ContextSwitches([int] $processId) {
    $table = @{}
    Get-CimInstance Win32_PerfRawData_PerfProc_Thread -Filter "IDProcess = $processId" |
        ForEach-Object { $table[$_.IDThread] = [long]$_.ContextSwitchesPersec }
    $table
}

# 測定の前後の両方にいたスレッド（メインと入力のスレッドを含む）が起きた回数の和。途中で消えた・生まれたスレッド（OS のスレッドプール）は数えない
function Get-Wakeups($before, $after) {
    ($after.Keys | Where-Object { $before.ContainsKey($_) } | ForEach-Object { $after[$_] - $before[$_] } | Measure-Object -Sum).Sum
}

# 待機の測定は利用者が触っていないときだけ有効。最後の入力の時刻（GetLastInputInfo）が測定中に変わったら無効と出す
Add-Type -Namespace Qas -Name Input -MemberDefinition @'
[StructLayout(LayoutKind.Sequential)] public struct LastInputInfo { public uint cbSize; public uint dwTime; }
[DllImport("user32.dll")] static extern bool GetLastInputInfo(ref LastInputInfo info);
public static uint LastTick() { var info = new LastInputInfo { cbSize = 8 }; GetLastInputInfo(ref info); return info.dwTime; }
'@

$work = Join-Path $env:TEMP ("jockey-qas-" + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $work | Out-Null
$process = $null
try {
    Copy-Item -LiteralPath $Exe -Destination $work
    $before = @(Get-Traces)
    $process = Start-Process -FilePath (Join-Path $work 'jockey.exe') -WorkingDirectory $work -PassThru
    Start-Sleep -Seconds $SettleSeconds
    $process.Refresh()
    if ($process.HasExited) { throw "jockey exited with code $($process.ExitCode)" }

    $cpu0 = $process.TotalProcessorTime
    $switches0 = Get-ContextSwitches $process.Id
    $input0 = [Qas.Input]::LastTick()
    Start-Sleep -Seconds $IdleSeconds
    $process.Refresh()
    $cpu1 = $process.TotalProcessorTime
    $switches1 = Get-ContextSwitches $process.Id
    $input1 = [Qas.Input]::LastTick()
    if ($process.HasExited) { throw "jockey exited during the idle period with code $($process.ExitCode)" }

    $tcp = @(Get-NetTCPConnection -OwningProcess $process.Id -ErrorAction SilentlyContinue)
    $udp = @(Get-NetUDPEndpoint -OwningProcess $process.Id -ErrorAction SilentlyContinue)
    $after = @(Get-Traces)
    $os = Get-CimInstance Win32_OperatingSystem

    [pscustomobject]@{
        Os                    = "$($os.Version) build $($os.BuildNumber)"
        ExeBytes              = (Get-Item -LiteralPath $Exe).Length
        IdleSeconds           = $IdleSeconds
        UserInputDuringIdle   = $input0 -ne $input1
        IdleCpuMs             = [math]::Round(($cpu1 - $cpu0).TotalMilliseconds, 3)
        IdleContextSwitches   = Get-Wakeups $switches0 $switches1
        StartupCpuMs          = [math]::Round($cpu0.TotalMilliseconds, 3)
        WorkingSetMB          = [math]::Round($process.WorkingSet64 / 1MB, 1)
        PeakWorkingSetMB      = [math]::Round($process.PeakWorkingSet64 / 1MB, 1)
        PrivateMB             = [math]::Round($process.PrivateMemorySize64 / 1MB, 1)
        Threads               = $process.Threads.Count
        Handles               = $process.HandleCount
        TcpConnections        = $tcp.Count
        UdpEndpoints          = $udp.Count
        FilesInExeFolder      = (Get-ChildItem -LiteralPath $work -Force | ForEach-Object Name) -join ','
        NewTracesOutsideFolder = (@($after | Where-Object { $before -notcontains $_ }) -join ',')
    } | Format-List
}
finally {
    if ($process -and -not $process.HasExited) { Stop-Process -Id $process.Id -Force; $process.WaitForExit() }
    Remove-Item -LiteralPath $work -Recurse -Force
}
