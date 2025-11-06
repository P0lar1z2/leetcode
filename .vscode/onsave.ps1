# PowerShell script - Windows version of onsave.sh

param(
    [Parameter(Mandatory=$true)]
    [string]$File
)

$TargetFile = "src\lib.rs"

if (-not (Test-Path $TargetFile)) {
    Write-Host "Error: Target file $TargetFile not found" -ForegroundColor Red
    exit 1
}

$content = Get-Content $TargetFile -Raw
$escapedFile = [regex]::Escape($File)

if ($content -notmatch $escapedFile) {
    Write-Host "Processing file: $File" -ForegroundColor Green

    $lines = Get-Content $TargetFile
    $newLines = @()
    $modified = $false

    foreach ($line in $lines) {
        if ($line -match 'CURRENT: &str = "') {
            $newLine = $line -replace '"[^"]*"', """$File"""
            $newLines += $newLine
            $modified = $true
            Write-Host "Updated CURRENT variable to: $File" -ForegroundColor Cyan
        } elseif ($line -like '*::dir!(pub*') {
            $newLine = $line.Replace('::dir!(pub ', '::dir!(')
            $newLines += $newLine
            $modified = $true
            Write-Host "Removed pub keyword" -ForegroundColor Yellow
        } elseif ($line -like '*::dir!(*' -and $line -notlike '*::dir!(pub*') {
            $newLine = $line.Replace('::dir!(', '::dir!(pub ')
            $newLines += $newLine
            $modified = $true
            Write-Host "Added pub keyword" -ForegroundColor Yellow
        } else {
            $newLines += $line
        }
    }

    if ($modified) {
        $newLines | Set-Content $TargetFile -Encoding UTF8
        Write-Host "Successfully updated $TargetFile" -ForegroundColor Green
    }
} else {
    Write-Host "File $File already exists in $TargetFile, skipping" -ForegroundColor Gray
}

