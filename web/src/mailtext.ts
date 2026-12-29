// Between the composer's markdown and the text people read. The editor escapes what would be
// markup ("&lt;", "2 \* 3"); the plain-text half of a mail, drafts and the Outbox hold the text
// as written.

/** Fenced code and code spans (kept as they are), an escape (skipped, so "\`" opens nothing). */
const CODE = /\\[\s\S]|(^|\n)[ \t>]*(`{3,}|~{3,})[^\n]*(?:\n[\s\S]*?)?(?:\n[ \t>]*\2[`~]*[ \t]*(?=\n|$)|$)|(`+)(?!`)(?:(?!\n[ \t>]*\n)[\s\S])*?[^`]\3(?!`)/g;

function outsideCode(md: string, fn: (text: string) => string): string {
  let out = "";
  let at = 0;
  for (const m of md.matchAll(CODE)) {
    if (m[0].startsWith("\\")) continue;
    out += fn(md.slice(at, m.index)) + m[0];
    at = m.index + m[0].length;
  }
  return out + fn(md.slice(at));
}

const ENTITIES: Record<string, string> = { lt: "<", gt: ">", amp: "&", quot: '"', nbsp: "\u00a0" };
const unescape = (s: string) =>
  s.replace(/\\([!-/:-@[-`{-~])|&(lt|gt|amp|quot|nbsp);/g, (_, c: string | undefined, e: string) => c ?? ENTITIES[e]!);

/** The composer's markdown as the text the person wrote. */
export const toPlain = (md: string) =>
  outsideCode(md, (t) =>
    unescape(
      t
        // The editor writes a bare address as a link to itself, and a blank line as &nbsp;.
        .replace(/(?<![!\\])\[((?:\\.|[^\]\\])+)\]\(([^)\s]+)\)/g, (all, text: string, url: string) => {
          const words = unescape(text);
          const to = unescape(url);
          return [to, to.replace(/^mailto:/, ""), to.replace(/^https?:\/\//, "")].some((x) => x === words || x === `${words}/`) ? text : all;
        })
        .replace(/^((?:> ?)*)&nbsp;$/gm, "$1")
        .replace(/ {2,}$/gm, "")
        // Leading spaces `literal` protected.
        .replace(/^((?:> ?)*)(\u00a0+)/gm, (_, q: string, s: string) => q + " ".repeat(s.length)),
    ),
  )
    // The signature mark is "-- ", with its space.
    .replace(/^--$(?=\n)/gm, "-- ");

/** Text from someone else (a quoted mail) as markdown that shows exactly that text: no markup, no
 *  links with another face, and above all no images, which would load from the sender's server. */
export const literal = (text: string) =>
  text
    .replace(/\r\n?/g, "\n")
    .split("\n")
    .map((line) => {
      const [, quotes = "", space = "", rest = ""] = line.match(/^((?:> ?)*)([ \t]*)(.*)$/s) ?? [];
      // Addresses stay whole, or their escapes would end up in the link.
      const words = rest
        .split(/(https?:\/\/[^\s<>()[\]`*\\]+|[\w.+-]+@[\w-]+(?:\.[\w-]+)+)/)
        .map((s, i) => (i % 2 ? s : s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/([\\`*_[\]~])/g, "\\$1")))
        .join("")
        // What would start a heading, rule, table or list.
        .replace(/^(#{1,6}(?=\s|$)|[-+](?=\s)|[-=:|][-=:| ]*$)/, "\\$1")
        .replace(/^(\d{1,9})([.)])(?=\s)/, "$1\\$2");
      return quotes + "\u00a0".repeat(space.replace(/\t/g, "    ").length) + words;
    })
    .join("\n");

/** A saved draft's text as markdown for the composer: its formatting counts, but tags, entities and
 *  backslashes are text, and images don't load, except the ones in the person's own `signature`. */
export const fromPlain = (text: string, signature: string) =>
  outsideCode(text, (t) =>
    t
      .replace(/\\(?=[!-/:-@[-`{-~])/g, "\\\\")
      .replace(/&(?=#?\w+;)/g, "&amp;")
      .replace(/<(?=\S)/g, "&lt;")
      .replace(/!\[(?:[^\]\n]*\]\([^)\n]*\))?/g, (img) => (img.length > 2 && signature.includes(img) ? img : `!\\${img.slice(1)}`)),
  );
