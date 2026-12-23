# How the dev runner (tools/dev.ps1) starts the game, tried with a cargo and a game that do nothing but write what they were told, in a throwaway folder.
# From rust/:  powershell -NoProfile -File tools\dev.tests.ps1      (some seconds, one core; it builds and opens nothing real)
$ErrorActionPreference = 'Stop'
$script:failed = 0
$root = Join-Path ([IO.Path]::GetTempPath()) ('dev-tests-' + [Guid]::NewGuid().ToString('N').Substring(0, 8))
$rust = Join-Path $root 'rust'
$path = $env:PATH
try {
    foreach ($d in 'tools', 'target\live', 'bin') { $null = New-Item -ItemType Directory -Force (Join-Path $rust $d) }
    Copy-Item (Join-Path $PSScriptRoot 'dev.ps1') "$rust\tools\dev.ps1"
    Set-Content "$rust\Cargo.toml" ''
    Add-Type -OutputType ConsoleApplication -OutputAssembly "$rust\target\live\desk.exe" -TypeDefinition 'public class P { public static void Main(string[] a) { System.IO.File.WriteAllText("told.txt", string.Join("|", a)); } }'
    Add-Type -OutputType ConsoleApplication -OutputAssembly "$rust\bin\cargo.exe" -TypeDefinition 'public class C { public static void Main() { } }'
    $env:PATH = "$rust\bin;$path"

    function Test-Start([string]$what, [string[]]$told, [string]$expected) {
        Remove-Item "$rust\told.txt" -ErrorAction SilentlyContinue
        $null = & powershell.exe -NoProfile -ExecutionPolicy Bypass -File "$rust\tools\dev.ps1" -WithGame @told
        $got = Get-Content "$rust\told.txt" -ErrorAction SilentlyContinue
        if ($got -ceq $expected) { Write-Host "ok    $what" -ForegroundColor Green } else { Write-Host "FAIL  $what ($got)" -ForegroundColor Red; $script:failed++ }
    }
    Test-Start 'told no place, as the overview starts it: world 3000' @('--who=rust-conversion') '--world=3000|--who=rust-conversion|--resume=new'
    Test-Start 'told nothing at all: world 3000' @() '--world=3000|--resume=new'
    Test-Start 'a world told: that one alone' @('--world=42', '--hour=10') '--world=42|--hour=10|--resume=new'
    Test-Start "a report's place: left as told" @('--from-report=a.txt') '--from-report=a.txt|--resume=new'
    Test-Start 'a view named: left as told' @('30km') '30km|--resume=new'
    $null = New-Item -ItemType Directory -Force "$rust\worlds\1km\card"; Set-Content "$rust\worlds\1km\card\view.txt" ''
    Test-Start "the browser's view is here: opened as before" @('--who=a') '--who=a|--resume=new'
} finally {
    $env:PATH = $path
    Remove-Item -Recurse -Force $root -ErrorAction SilentlyContinue
}
Write-Host $(if ($script:failed) { "$($script:failed) failed" } else { 'all hold' })
exit $script:failed
