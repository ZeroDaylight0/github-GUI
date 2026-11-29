/**
 * Small line-by-line syntax highlighter: strings, comments, numbers and keywords. A diff
 * shows fragments, so it works on one line at a time and stays cheap on long files.
 */

export type Kind = "" | "kw" | "str" | "com" | "num";

export interface Token {
  text: string;
  kind: Kind;
}

interface Language {
  keywords: Set<string>;
  line: string[];
  block?: boolean;
  hash?: boolean;
}

const words = (s: string) => new Set(s.split(" "));

const c: Language = {
  keywords: words(
    "abstract as async await break case catch class const continue default defer do else enum export extends final finally fn for from func function go if impl implements import in instanceof interface internal let loop match mod mut namespace new null nil of operator override package private protected pub public readonly ref return self static struct super switch this throw throws trait true false try type typedef typeof undefined unsafe use using var virtual void volatile where while yield int long float double char bool string",
  ),
  line: ["//"],
  block: true,
};
const python: Language = {
  keywords: words("and as assert async await break class continue def del elif else except False finally for from global if import in is lambda None nonlocal not or pass raise return True try while with yield self"),
  line: ["#"],
};
const shell: Language = {
  keywords: words("if then else elif fi for while do done case esac function return local export true false null yes no on off param foreach"),
  line: ["#"],
};
const sql: Language = {
  keywords: words("select from where insert into update delete create table alter drop join left right inner outer on group by order having limit and or not null primary key foreign references values set as SELECT FROM WHERE INSERT INTO UPDATE DELETE CREATE TABLE ALTER DROP JOIN LEFT RIGHT INNER OUTER ON GROUP BY ORDER HAVING LIMIT AND OR NOT NULL PRIMARY KEY FOREIGN REFERENCES VALUES SET AS"),
  line: ["--"],
  block: true,
};
const plain: Language = { keywords: words("true false null"), line: [] };
const css: Language = { keywords: words("important media supports keyframes from to"), line: [], block: true };

const byExtension: Record<string, Language> = {};
const register = (language: Language, extensions: string) => extensions.split(" ").forEach((e) => (byExtension[e] = language));
register(c, "js jsx ts tsx mjs cjs svelte vue rs go java kt c h cc cpp hpp cs swift scala php dart proto");
register(python, "py pyi rb");
register(shell, "sh bash zsh ps1 psm1 yml yaml toml ini cfg conf dockerfile makefile env");
register(sql, "sql");
register(plain, "json");
register(css, "css scss less");

export function languageOf(path: string): Language | null {
  const name = path.split(/[\\/]/).pop()!.toLowerCase();
  return byExtension[name.includes(".") ? name.split(".").pop()! : name] ?? null;
}

const MAX_LINE = 2000;

export function highlight(text: string, language: Language | null): Token[] {
  if (!language || text.length > MAX_LINE) return [{ text, kind: "" }];
  const comment = [...language.line.map((m) => m.replace(/[/#-]/g, "\\$&") + ".*"), ...(language.block ? ["\\/\\*.*?(?:\\*\\/|$)", "^\\s*\\*(?:\\s.*|\\/.*)?$"] : [])];
  const pattern = new RegExp(
    [
      `(?<str>"(?:\\\\.|[^"\\\\])*"?|'(?:\\\\.|[^'\\\\])*'|\`(?:\\\\.|[^\`\\\\])*\`?)`,
      comment.length ? `(?<com>${comment.join("|")})` : "(?<com>(?!))",
      "(?<num>\\b(?:0x[0-9a-fA-F]+|\\d+(?:\\.\\d+)?)\\b)",
      "(?<word>[A-Za-z_][A-Za-z0-9_]*)",
    ].join("|"),
    "g",
  );
  const out: Token[] = [];
  let last = 0;
  const push = (t: string, kind: Kind) => {
    const prev = out.at(-1);
    if (prev && prev.kind === kind) prev.text += t;
    else out.push({ text: t, kind });
  };
  for (const m of text.matchAll(pattern)) {
    const g = m.groups!;
    const kind: Kind = g.str !== undefined ? "str" : g.com !== undefined ? "com" : g.num !== undefined ? "num" : language.keywords.has(g.word) ? "kw" : "";
    if (!kind) continue;
    if (m.index > last) push(text.slice(last, m.index), "");
    push(m[0], kind);
    last = m.index + m[0].length;
  }
  if (last < text.length) push(text.slice(last), "");
  return out;
}

export interface Piece extends Token {
  /** Inside a changed word. */
  mark: boolean;
}

/** Splits highlighted tokens at the edges of the changed ranges. */
export function withMarks(tokens: Token[], ranges: [number, number][] | undefined): Piece[] {
  if (!ranges?.length) return tokens.map((t) => ({ ...t, mark: false }));
  const out: Piece[] = [];
  let at = 0;
  for (const t of tokens) {
    const end = at + t.text.length;
    let from = at;
    for (const [a, b] of ranges) {
      if (b <= from || a >= end) continue;
      if (a > from) out.push({ text: t.text.slice(from - at, a - at), kind: t.kind, mark: false });
      const stop = Math.min(b, end);
      out.push({ text: t.text.slice(Math.max(a, from) - at, stop - at), kind: t.kind, mark: true });
      from = stop;
    }
    if (from < end) out.push({ text: t.text.slice(from - at), kind: t.kind, mark: false });
    at = end;
  }
  return out;
}
