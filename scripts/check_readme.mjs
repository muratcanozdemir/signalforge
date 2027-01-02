// Every chapter in the book's summary must be linked from the README, and the reverse, and links
// between chapters must work.
import { existsSync, readFileSync } from "node:fs";

const read = (path) => readFileSync(new URL(`../${path}`, import.meta.url), "utf8");
const chapters = [...read("doc/SUMMARY.md").matchAll(/^- \[.*?\]\((.+?)\.md\)/gm)].map((m) => m[1]);
const linked = [...read("README.md").matchAll(/signalforge\/([\w-]+)\.html/g)].map((m) => m[1]);
const missing = chapters.filter((c) => !linked.includes(c));
const extra = linked.filter((c) => !chapters.includes(c));
if (missing.length || extra.length) {
  console.error(`README is out of step with the book. Missing: ${missing}. Unknown: ${extra}.`);
  process.exit(1);
}
// Links from one page of the book to another must lead somewhere. mdBook does not check.
const broken = ["introduction", ...chapters].flatMap((page) =>
  [...read(`doc/${page}.md`).matchAll(/\]\(([\w-]+\.md)(?:#[\w-]*)?\)/g)]
    .filter(([, to]) => !existsSync(new URL(`../doc/${to}`, import.meta.url)))
    .map(([, to]) => `${page}.md -> ${to}`),
);
if (broken.length) {
  console.error(`Broken links between pages: ${broken.join(", ")}`);
  process.exit(1);
}
console.log(`README lists all ${chapters.length} chapters.`);
