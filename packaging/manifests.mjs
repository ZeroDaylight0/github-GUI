#!/usr/bin/env node
// Writes the winget, Chocolatey and AUR manifests for one release from its SHA256SUMS file.
//
//   node packaging/manifests.mjs v0.4.0 dist/grafit-v0.4.0-SHA256SUMS.txt [out-dir]
//
// Output: <out>/winget/<version>/*.yaml, <out>/chocolatey/{grafit.nuspec,tools/*.ps1} and
// <out>/aur/PKGBUILD.
// The release workflow runs it and attaches the result; submitting to winget-pkgs, the
// Chocolatey community feed and the AUR stays a manual step for the maintainer.
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const [tag, sumsFile, outArg] = process.argv.slice(2);
if (!tag || !sumsFile) {
  console.error("usage: node packaging/manifests.mjs <tag> <SHA256SUMS file> [out-dir]");
  process.exit(2);
}
const version = tag.replace(/^v/, "");
const out = outArg ?? dirname(fileURLToPath(import.meta.url));
const repo = "https://github.com/ZeroDaylight0/github-GUI";
const download = (file) => `${repo}/releases/download/${tag}/${file}`;

const sums = Object.fromEntries(
  readFileSync(sumsFile, "utf8")
    .split("\n")
    .map((l) => l.trim().split(/\s+\*?/))
    .filter(([hash, file]) => hash && file)
    .map(([hash, file]) => [file, hash.toUpperCase()]),
);
const pick = (suffix) => {
  const file = `grafit-${tag}-${suffix}`;
  return sums[file] ? { file, url: download(file), sha: sums[file] } : null;
};

const setup = { x64: pick("windows-x64-setup.exe"), x86: pick("windows-x86-setup.exe") };
const msi = { x64: pick("windows-x64.msi"), x86: pick("windows-x86.msi") };
if (!setup.x64) {
  console.error(`No grafit-${tag}-windows-x64-setup.exe in ${sumsFile}`);
  process.exit(1);
}

const id = "ZeroDaylight0.Grafit";
const schema = "1.6.0";
const summary = "Fast desktop client for Git, GitHub, GitLab and Gitea";
const description =
  "Grafit is a fast desktop client for Git with a simple mode for everyday work and an advanced mode for branches, pull requests, CI and releases. It works with GitHub, GitLab, Gitea, Bitbucket and Azure DevOps.";

function write(path, text) {
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, text.trimStart());
  console.log(path);
}

// ---------- winget ----------
const installers = [];
for (const [arch, a] of Object.entries(setup)) {
  if (!a) continue;
  installers.push(`  - Architecture: ${arch}
    InstallerType: nullsoft
    Scope: user
    InstallerUrl: ${a.url}
    InstallerSha256: ${a.sha}`);
}
for (const [arch, a] of Object.entries(msi)) {
  if (!a) continue;
  installers.push(`  - Architecture: ${arch}
    InstallerType: wix
    Scope: machine
    InstallerUrl: ${a.url}
    InstallerSha256: ${a.sha}`);
}
const wg = join(out, "winget", version);
write(
  join(wg, `${id}.yaml`),
  `
# yaml-language-server: $schema=https://aka.ms/winget-manifest.version.${schema}.schema.json
PackageIdentifier: ${id}
PackageVersion: ${version}
DefaultLocale: en-US
ManifestType: version
ManifestVersion: ${schema}
`,
);
write(
  join(wg, `${id}.installer.yaml`),
  `
# yaml-language-server: $schema=https://aka.ms/winget-manifest.installer.${schema}.schema.json
PackageIdentifier: ${id}
PackageVersion: ${version}
MinimumOSVersion: 10.0.17763.0
Dependencies:
  PackageDependencies:
    - PackageIdentifier: Git.Git
Installers:
${installers.join("\n")}
ManifestType: installer
ManifestVersion: ${schema}
`,
);
write(
  join(wg, `${id}.locale.en-US.yaml`),
  `
# yaml-language-server: $schema=https://aka.ms/winget-manifest.defaultLocale.${schema}.schema.json
PackageIdentifier: ${id}
PackageVersion: ${version}
PackageLocale: en-US
Publisher: Grafit
PublisherUrl: ${repo}
PackageName: Grafit
PackageUrl: ${repo}
License: MIT
LicenseUrl: ${repo}/blob/main/LICENSE
ShortDescription: ${summary}
Description: ${description}
Moniker: grafit
Tags:
  - git
  - github
  - gitlab
  - gitea
  - version-control
ReleaseNotesUrl: ${repo}/releases/tag/${tag}
ManifestType: defaultLocale
ManifestVersion: ${schema}
`,
);

// ---------- Chocolatey ----------
const choco = join(out, "chocolatey");
write(
  join(choco, "grafit.nuspec"),
  `
<?xml version="1.0" encoding="utf-8"?>
<package xmlns="http://schemas.microsoft.com/packaging/2015/06/nuspec.xsd">
  <metadata>
    <id>grafit</id>
    <version>${version}</version>
    <title>Grafit</title>
    <authors>Grafit</authors>
    <projectUrl>${repo}</projectUrl>
    <licenseUrl>${repo}/blob/main/LICENSE</licenseUrl>
    <requireLicenseAcceptance>false</requireLicenseAcceptance>
    <projectSourceUrl>${repo}</projectSourceUrl>
    <releaseNotes>${repo}/releases/tag/${tag}</releaseNotes>
    <tags>git github gitlab gitea gui</tags>
    <summary>${summary}</summary>
    <description>${description}</description>
    <dependencies>
      <dependency id="git" />
    </dependencies>
  </metadata>
  <files>
    <file src="tools\\**" target="tools" />
  </files>
</package>
`,
);
const x86 = setup.x86 ?? setup.x64;
write(
  join(choco, "tools", "chocolateyinstall.ps1"),
  `
$ErrorActionPreference = 'Stop'
$packageArgs = @{
  packageName    = 'grafit'
  fileType       = 'exe'
  url            = '${x86.url}'
  checksum       = '${x86.sha}'
  checksumType   = 'sha256'
  url64bit       = '${setup.x64.url}'
  checksum64     = '${setup.x64.sha}'
  checksumType64 = 'sha256'
  silentArgs     = '/S'
  validExitCodes = @(0)
}
Install-ChocolateyPackage @packageArgs
`,
);
write(
  join(choco, "tools", "chocolateyuninstall.ps1"),
  `
$ErrorActionPreference = 'Stop'
[array]$key = Get-UninstallRegistryKey -SoftwareName 'Grafit*'
if ($key.Count -eq 1) {
  $uninstall = $key[0].UninstallString -replace '"', ''
  Uninstall-ChocolateyPackage -PackageName 'grafit' -FileType 'exe' -SilentArgs '/S' -File $uninstall
}
`,
);

// ---------- Arch User Repository (repackages the .deb) ----------
const deb = pick("linux-amd64.deb");
if (deb) {
  write(
    join(out, "aur", "PKGBUILD"),
    `
pkgname=grafit-bin
pkgver=${version}
pkgrel=1
pkgdesc="${summary}"
arch=('x86_64')
url="${repo}"
license=('MIT')
depends=('git' 'webkit2gtk-4.1' 'gtk3' 'libappindicator-gtk3')
provides=('grafit')
conflicts=('grafit')
options=('!strip' '!debug')
source=("${deb.file}::${deb.url}")
noextract=("${deb.file}")
sha256sums=('${deb.sha.toLowerCase()}')

package() {
  bsdtar -xOf "${deb.file}" 'data.tar*' | bsdtar -xf - -C "$pkgdir"
}
`,
  );
}
