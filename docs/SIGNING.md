# Code signing

Windows shows "Windows protected your PC" (SmartScreen) for executables that are not signed with a code signing certificate. Grafit releases are not signed yet.

## Plan: free signing for open source through SignPath Foundation

[SignPath Foundation](https://signpath.org) signs open source projects for free with its own certificate. The steps:

1. The project owner applies at <https://signpath.org/apply> with the repository link.
2. After approval SignPath provides an organization ID, a project slug and an API token.
3. Add them to the repository: secret `SIGNPATH_API_TOKEN`, variables `SIGNPATH_ORGANIZATION_ID` and `SIGNPATH_PROJECT_SLUG`.
4. The release workflow then sends the Windows `.exe` files to SignPath and attaches the signed files to the release.

Until then, to run an unsigned build on Windows: click **More info → Run anyway** in the SmartScreen dialog. On macOS, right-click the app and choose **Open** the first time.

Every release includes `SHA256SUMS.txt` so downloads can be verified:

```powershell
Get-FileHash .\grafit-v0.3.0-windows-x64-setup.exe -Algorithm SHA256
```
