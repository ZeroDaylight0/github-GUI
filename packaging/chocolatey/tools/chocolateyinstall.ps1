$ErrorActionPreference = 'Stop'
$packageArgs = @{
  packageName    = 'grafit'
  fileType       = 'exe'
  url            = 'https://github.com/ZeroDaylight0/github-GUI/releases/download/v1.0.1/grafit-v1.0.1-windows-x86-setup.exe'
  checksum       = '320DCC03755AD950B33F0BE272C678245B2792E426C922B392E615FE33071ABD'
  checksumType   = 'sha256'
  url64bit       = 'https://github.com/ZeroDaylight0/github-GUI/releases/download/v1.0.1/grafit-v1.0.1-windows-x64-setup.exe'
  checksum64     = 'E629857E1E0F31E224A136856E7719D4E009802D9D6CF7AB619C618533564423'
  checksumType64 = 'sha256'
  silentArgs     = '/S'
  validExitCodes = @(0)
}
Install-ChocolateyPackage @packageArgs
