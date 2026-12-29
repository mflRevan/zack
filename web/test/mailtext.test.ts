// Node runs this as it is: `pnpm test`.
import assert from "node:assert/strict";
import { test } from "node:test";
import { Marked } from "marked";
import { fromPlain, literal, toPlain } from "../src/mailtext.ts";

const md = new Marked({ gfm: true, breaks: true });
const html = (s: string) => md.parse(s, { async: false });
const quote = (s: string) => s.split("\n").map((l) => `> ${l}`).join("\n");

const hostile = [
  "a < b & c > d &amp; x",
  "![x](http://t.example/p.png)",
  "` \n\n![x](http://t/p.png)\n\n `",
  "<img src=http://t/p.png>",
  "```\n![x](http://t/p)\n```\nafter ![y](http://t/q)",
  "> > nested\n> ![z](http://t/z)",
  "# head\n---\n- a\n+ b\n1. one\n* s\n    indented",
  "snake_case a*b*c ~x~ [l](http://e.org) https://e.org/a_b?x=1&y=2 first_last@x.org",
  "a | b\n--- | ---\n1 | 2",
  "C:\\path\\_x \\* y",
  "[![a](http://t/i)](http://l)",
  "![a][r]\n\n[r]: http://t/i",
];

test("a quoted mail reads as it was and loads nothing", () => {
  for (const s of hostile) {
    assert.equal(toPlain(literal(s)), s);
    for (const shown of [literal(s), quote(literal(s))]) assert.doesNotMatch(html(shown), /<img/i, JSON.stringify(s));
  }
});

test("a reopened draft loads no images but the signature's own", () => {
  for (const s of hostile) assert.doesNotMatch(html(fromPlain(s, "")), /<img/i, JSON.stringify(s));
  const signature = "![logo](https://me.example/logo.png)";
  assert.match(html(fromPlain(`Hi\n\n-- \n${signature}`, signature)), /<img/);
});

test("the plain text is what was written", () => {
  assert.equal(toPlain("Tom &amp; Jerry &lt;3 2 \\* 3\n\n`a &lt; b`\n\n--\nAlex"), "Tom & Jerry <3 2 * 3\n\n`a &lt; b`\n\n-- \nAlex");
  assert.equal(toPlain("[https://x.org/a\\_b](https://x.org/a_b) [me@x.org](mailto:me@x.org)"), "https://x.org/a_b me@x.org");
});
