# Run from any directory with Rust MSVC, Visual Studio C++ Build Tools and the .NET SDK.
$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
try {
    $metadata = cargo metadata --format-version 1 --no-deps --locked | ConvertFrom-Json
    if ($LASTEXITCODE -ne 0) { throw 'Cannot read the Cargo workspace.' }
    $version = ($metadata.packages | Where-Object name -eq 'smooth-shell').version
    if ($version -notmatch '^\d+\.\d+\.\d+$') { throw 'MSI builds require a numeric version.' }
    if ((rustc -vV) -notcontains 'host: x86_64-pc-windows-msvc') { throw 'Use the x64 Windows MSVC toolchain.' }

    cargo build --release --locked -p smooth-shell --features msi
    if ($LASTEXITCODE -ne 0) { throw 'Smooth Pro failed to build.' }
    $exe = Join-Path $metadata.target_directory 'release\smooth.exe'
    $reported = & $exe --version | Out-String
    if ($LASTEXITCODE -ne 0 -or $reported.Trim() -ne "Smooth Pro $version") { throw 'Unexpected Smooth Pro version.' }

    # The license presented by Windows Installer always comes from the working tree.
    New-Item -Type Directory -Force -Path installer\obj, out | Out-Null
    $license = [IO.File]::ReadAllText((Resolve-Path LICENSE)).Replace('\','\\').Replace('{','\{').Replace('}','\}')
    $rtf = '{\rtf1\ansi\deff0{\fonttbl{\f0 Segoe UI;}}\f0\fs18 ' + ($license -replace '\r?\n', '\par ') + '}'
    [IO.File]::WriteAllText((Join-Path $PSScriptRoot 'installer\obj\License.rtf'), $rtf, [Text.Encoding]::ASCII)
    dotnet build installer\Smooth.wixproj --no-incremental -c Release "-p:SmoothVersion=$version" "-p:SmoothBinary=$exe" --output "$PSScriptRoot\installer\bin\release"
    if ($LASTEXITCODE -ne 0) { throw 'WiX failed to build the MSI.' }
    $package = "Smooth-Pro-$version-x64.msi"
    # Rebuilding an MSI invalidates its previous detached signature.
    if (Test-Path -LiteralPath "out\$package.sig") { Remove-Item -LiteralPath "out\$package.sig" }
    Copy-Item -LiteralPath "installer\bin\release\$package" -Destination "out\$package"
    Get-FileHash "out\$package" -Algorithm SHA256 | Format-List
}
finally {
    Pop-Location
}
