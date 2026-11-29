import { expect, test } from "@playwright/test";
import { render } from "../../src/lib/ai/markdown";

const html = (md: string) =>
  render(md)
    .map((s) => (s.kind === "html" ? s.html : `[code ${s.lang}]${s.code}[/code]`))
    .join("");

test("model output cannot inject markup", () => {
  const out = html('<img src=x onerror=alert(1)> **<script>x</script>** [a](javascript:alert(1)) `<b>`');
  expect(out).not.toMatch(/<img|<script|<b>|href="javascript/);
  expect(out).toContain("&lt;img");
  expect(out).toContain("<code>&lt;b&gt;</code>");
});

test("formatting, lists, links and code blocks", () => {
  expect(html("# Title\n\n- **one**\n- *two*\n\n1. a\n2. b")).toBe("<h3>Title</h3><ul><li><strong>one</strong></li><li><em>two</em></li></ul><ol><li>a</li><li>b</li></ol>");
  expect(html("see [docs](https://git-scm.com/docs)")).toBe('<p>see <a href="https://git-scm.com/docs" rel="noreferrer">docs</a></p>');
  expect(html("before\n```bash\ngit status\n```\nafter")).toBe("<p>before</p>[code bash]git status[/code]<p>after</p>");
  // A fence still streaming is already a code block.
  expect(html("```\nfeat: x")).toBe("[code ]feat: x[/code]");
  expect(html("snake_case_name stays")).toBe("<p>snake_case_name stays</p>");
});
