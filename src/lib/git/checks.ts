/** GitHub rejects files over 100 MB; warn earlier so the user can pick Git LFS. */
export const LFS_THRESHOLD = 50 * 1024 * 1024;

const SECRET_NAMES = new Set([
  ".env",
  ".npmrc",
  ".pypirc",
  ".netrc",
  "id_rsa",
  "id_dsa",
  "id_ecdsa",
  "id_ed25519",
  "credentials.json",
  "service-account.json",
  "secrets.json",
  "secrets.yml",
  "secrets.yaml",
]);

const SECRET_EXT = [".pem", ".key", ".p12", ".pfx", ".keystore", ".jks", ".kdbx"];
const SAFE_SUFFIX = [".example", ".sample", ".template", ".dist"];

export function baseName(path: string): string {
  const i = path.lastIndexOf("/");
  return i === -1 ? path : path.slice(i + 1);
}

/** Heuristic: file names that usually hold passwords, tokens or private keys. */
export function looksSecret(path: string): boolean {
  const name = baseName(path).toLowerCase();
  if (SAFE_SUFFIX.some((s) => name.endsWith(s))) return false;
  if (SECRET_NAMES.has(name)) return true;
  if (name.startsWith(".env.")) return true;
  return SECRET_EXT.some((ext) => name.endsWith(ext));
}

export function needsLfs(size: number | null): boolean {
  return size !== null && size >= LFS_THRESHOLD;
}
