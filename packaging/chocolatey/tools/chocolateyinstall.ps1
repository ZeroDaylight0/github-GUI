$ErrorActionPreference = 'Stop'
$packageArgs = @{
  packageName    = 'grafit'
  fileType       = 'exe'
  url            = 'https://github.com/ZeroDaylight0/github-GUI/releases/download/v1.0.0/grafit-v1.0.0-windows-x86-setup.exe'
  checksum       = '0D0FDC85E3E5009D1A94ECEB68D052FA2A1FF8F41FB69131C3AF7B7D24C1743A'
  checksumType   = 'sha256'
  url64bit       = 'https://github.com/ZeroDaylight0/github-GUI/releases/download/v1.0.0/grafit-v1.0.0-windows-x64-setup.exe'
  checksum64     = 'F443EDB45C9475958BD43E982A7C5E80A3B5312EDA73852F9C5BDCA849313BA1'
  checksumType64 = 'sha256'
  silentArgs     = '/S'
  validExitCodes = @(0)
}
Install-ChocolateyPackage @packageArgs
