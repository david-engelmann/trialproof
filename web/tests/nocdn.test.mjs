import assert from "node:assert/strict";
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { dirname, extname, resolve } from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const webRoot = resolve(here, "..");

const BANNED_CDN_PATTERNS = [
  /fonts\.googleapis\.com/i,
  /fonts\.gstatic\.com/i,
  /unpkg\.com/i,
  /cdn\.jsdelivr\.net/i,
  /cdnjs\.cloudflare\.com/i,
  /cdn\.tailwindcss\.com/i,
  /esm\.sh/i,
  /ajax\.googleapis\.com/i,
];

function walkFiles(dir) {
  const out = [];
  for (const entry of readdirSync(dir)) {
    const full = resolve(dir, entry);
    const st = statSync(full);
    if (st.isDirectory()) {
      out.push(...walkFiles(full));
    } else {
      out.push(full);
    }
  }
  return out;
}

const TEXT_EXTS = new Set([".html", ".js", ".mjs", ".css", ".svg", ".json", ".ts", ".tsx"]);

test("Zero external CDN URLs exist in web/src, web/index.html, or web/public", () => {
  const roots = [resolve(webRoot, "src"), resolve(webRoot, "public")];
  const files = [resolve(webRoot, "index.html")];
  for (const r of roots) {
    if (existsSync(r)) files.push(...walkFiles(r));
  }
  for (const f of files) {
    if (!TEXT_EXTS.has(extname(f))) continue;
    if (f.endsWith("generated.json")) continue;
    const text = readFileSync(f, "utf8");
    for (const pat of BANNED_CDN_PATTERNS) {
      assert.ok(!pat.test(text), `Found banned CDN reference ${pat} in ${f}`);
    }
  }
});

test("Zero external CDN URLs exist in web/dist (when built)", () => {
  const distDir = resolve(webRoot, "dist");
  if (!existsSync(distDir)) return;
  const files = walkFiles(distDir);
  assert.ok(files.some((f) => f.endsWith("index.html")), "dist/index.html missing");
  assert.ok(files.some((f) => f.endsWith("_headers")), "dist/_headers missing");
  assert.ok(files.some((f) => f.endsWith("og-image.png")), "dist/og-image.png missing");
  for (const f of files) {
    if (!TEXT_EXTS.has(extname(f))) continue;
    const text = readFileSync(f, "utf8");
    for (const pat of BANNED_CDN_PATTERNS) {
      assert.ok(!pat.test(text), `Found banned CDN reference ${pat} in built ${f}`);
    }
  }
});
