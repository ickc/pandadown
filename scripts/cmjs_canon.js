// stdin: a JSON array of markdown documents; stdout: a JSON array of their
// commonmark.js trees in a common form (see cmjs_check.py). With --smart,
// commonmark.js's smart punctuation (quotes, dashes, ellipses).
const { Parser } = require("commonmark");

function inlines(node) {
  const out = [];
  for (let c = node.firstChild; c; c = c.next) {
    switch (c.type) {
      case "text": out.push(["text", c.literal]); break;
      case "softbreak": out.push(["soft"]); break;
      case "linebreak": out.push(["hard"]); break;
      case "code": out.push(["code", c.literal]); break;
      case "html_inline": out.push(["html", c.literal]); break;
      case "emph": out.push(["emph", inlines(c)]); break;
      case "strong": out.push(["strong", inlines(c)]); break;
      case "link": out.push(["link", c.destination || "", c.title || "", inlines(c)]); break;
      case "image": out.push(["image", c.destination || "", c.title || "", inlines(c)]); break;
      default: out.push(["?" + c.type]);
    }
  }
  return out;
}

function blocks(node, tight) {
  const out = [];
  for (let c = node.firstChild; c; c = c.next) {
    switch (c.type) {
      case "paragraph": out.push([tight ? "plain" : "para", inlines(c)]); break;
      case "heading": out.push(["heading", c.level, inlines(c)]); break;
      case "block_quote": out.push(["quote", blocks(c, false)]); break;
      case "thematic_break": out.push(["hr"]); break;
      case "code_block": out.push(["code", (c.info || "").split(/[ \t]/)[0], c.literal]); break;
      case "html_block": out.push(["html", c.literal]); break;
      case "list": {
        const items = [];
        for (let i = c.firstChild; i; i = i.next) items.push(blocks(i, c.listTight));
        out.push(c.listType === "bullet"
          ? ["bullets", items]
          : ["ordered", c.listStart, c.listDelimiter === ")" ? ")" : ".", items]);
        break;
      }
      default: out.push(["?" + c.type]);
    }
  }
  return out;
}

let input = "";
process.stdin.setEncoding("utf8");
process.stdin.on("data", (d) => (input += d));
process.stdin.on("end", () => {
  const docs = JSON.parse(input);
  const parser = new Parser({ smart: process.argv.includes("--smart") });
  process.stdout.write(JSON.stringify(docs.map((d) => blocks(parser.parse(d), false))));
});
