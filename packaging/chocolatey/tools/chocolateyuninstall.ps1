$ErrorActionPreference = 'Stop'
[array]$key = Get-UninstallRegistryKey -SoftwareName 'Grafit*'
if ($key.Count -eq 1) {
  $uninstall = $key[0].UninstallString -replace '"', ''
  Uninstall-ChocolateyPackage -PackageName 'grafit' -FileType 'exe' -SilentArgs '/S' -File $uninstall
}
