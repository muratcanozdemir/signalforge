// Every chapter in the book's summary must be linked from the README, and the reverse.
import { readFileSync } from "node:fs";

const read = (path) => readFileSync(new URL(`../${path}`, import.meta.url), "utf8");
const chapters = [...read("doc/SUMMARY.md").matchAll(/^- \[.*?\]\((.+?)\.md\)/gm)].map((m) => m[1]);
const linked = [...read("README.md").matchAll(/signalforge\/([\w-]+)\.html/g)].map((m) => m[1]);
const missing = chapters.filter((c) => !linked.includes(c));
const extra = linked.filter((c) => !chapters.includes(c));
if (missing.length || extra.length) {
  console.error(`README is out of step with the book. Missing: ${missing}. Unknown: ${extra}.`);
  process.exit(1);
}
console.log(`README lists all ${chapters.length} chapters.`);
