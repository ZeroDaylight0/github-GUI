$ErrorActionPreference = 'Stop'
$packageArgs = @{
  packageName    = 'grafit'
  fileType       = 'exe'
  url            = 'https://github.com/ZeroDaylight0/github-GUI/releases/download/v0.3.0/grafit-v0.3.0-windows-x86-setup.exe'
  checksum       = '5A401D631B69A8186F16DB4EE04154E1BB7363E0A60E0684DAAA8A570E356F5A'
  checksumType   = 'sha256'
  url64bit       = 'https://github.com/ZeroDaylight0/github-GUI/releases/download/v0.3.0/grafit-v0.3.0-windows-x64-setup.exe'
  checksum64     = '946458BA9BCE2E8C926032B2027CFCBF27E5512544032E26707D04089808B2BA'
  checksumType64 = 'sha256'
  silentArgs     = '/S'
  validExitCodes = @(0)
}
Install-ChocolateyPackage @packageArgs
