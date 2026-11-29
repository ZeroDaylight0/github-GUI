/**
 * A small Markdown renderer for assistant answers. Everything is HTML-escaped first and
 * only a fixed set of tags is produced, so model output can never inject markup or script.
 * Supports fenced code, inline code, headings, lists, quotes, bold, italic and links.
 */

export type Segment = { kind: "html"; html: string } | { kind: "code"; lang: string; code: string };

const esc = (s: string) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");

function inline(text: string): string {
  // Inline code first, so its content is not formatted further.
  const parts = text.split(/(`[^`\n]+`)/g);
  return parts
    .map((p) => {
      if (p.length > 2 && p.startsWith("`") && p.endsWith("`")) return `<code>${esc(p.slice(1, -1))}</code>`;
      let s = esc(p);
      s = s.replace(/\[([^\]\n]+)\]\((https?:\/\/[^\s)]+)\)/g, (_m, label: string, url: string) => `<a href="${url}" rel="noreferrer">${label}</a>`);
      s = s.replace(/\*\*([^*\n]+)\*\*/g, "<strong>$1</strong>");
      s = s.replace(/(^|[^*\w])\*([^*\n]+)\*(?![*\w])/g, "$1<em>$2</em>");
      s = s.replace(/(^|[^_\w])_([^_\n]+)_(?![_\w])/g, "$1<em>$2</em>");
      return s;
    })
    .join("");
}

/**
 * Splits an answer into HTML runs and fenced code blocks, so the caller can give code
 * blocks their own copy and apply buttons. An unclosed fence (a reply still streaming)
 * is a code block too.
 */
export function render(md: string): Segment[] {
  const segments: Segment[] = [];
  let out: string[] = [];
  const flushHtml = () => {
    if (out.length) segments.push({ kind: "html", html: out.join("") });
    out = [];
  };
  const lines = md.replace(/\r\n/g, "\n").split("\n");
  let list: "ul" | "ol" | null = null;
  let para: string[] = [];

  const flushPara = () => {
    if (para.length) out.push(`<p>${para.map(inline).join("<br>")}</p>`);
    para = [];
  };
  const closeList = () => {
    if (list) out.push(`</${list}>`);
    list = null;
  };

  for (let i = 0; i < lines.length; i++) {
    const line = lines[i];
    const fence = /^\s*(```+|~~~+)\s*([\w+#.-]*)\s*$/.exec(line);
    if (fence) {
      flushPara();
      closeList();
      const mark = fence[1];
      const code: string[] = [];
      i++;
      while (i < lines.length && !lines[i].trim().startsWith(mark)) code.push(lines[i++]);
      flushHtml();
      segments.push({ kind: "code", lang: fence[2] ?? "", code: code.join("\n") });
      continue;
    }
    if (!line.trim()) {
      flushPara();
      closeList();
      continue;
    }
    const h = /^(#{1,4})\s+(.*)$/.exec(line);
    if (h) {
      flushPara();
      closeList();
      const level = Math.min(4, h[1].length + 2);
      out.push(`<h${level}>${inline(h[2])}</h${level}>`);
      continue;
    }
    const ul = /^\s*[-*+]\s+(.*)$/.exec(line);
    const ol = /^\s*\d+[.)]\s+(.*)$/.exec(line);
    if (ul || ol) {
      flushPara();
      const kind = ul ? "ul" : "ol";
      if (list !== kind) {
        closeList();
        out.push(`<${kind}>`);
        list = kind;
      }
      out.push(`<li>${inline((ul ?? ol)![1])}</li>`);
      continue;
    }
    const q = /^>\s?(.*)$/.exec(line);
    if (q) {
      flushPara();
      closeList();
      out.push(`<blockquote>${inline(q[1])}</blockquote>`);
      continue;
    }
    closeList();
    para.push(line);
  }
  flushPara();
  closeList();
  flushHtml();
  return segments;
}
