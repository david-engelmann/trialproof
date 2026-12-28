import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const webRoot = resolve(here, "..");
const repoRoot = resolve(webRoot, "..");

const dataPath = resolve(repoRoot, "docs/data.json");
const suitePath = resolve(repoRoot, "suites/suite-v1-launch.json");
const outPath = resolve(webRoot, "src/data/generated.json");

const index = JSON.parse(readFileSync(dataPath, "utf8"));
const suiteSpec = JSON.parse(readFileSync(suitePath, "utf8"));

const payload = {
  index,
  suiteSpec,
};

mkdirSync(dirname(outPath), { recursive: true });
writeFileSync(outPath, JSON.stringify(payload), "utf8");

console.log(
  `[sync-data] wrote ${outPath} (${index.records?.length ?? 0} runs, ${suiteSpec.models?.length ?? 0} suite models)`
);
