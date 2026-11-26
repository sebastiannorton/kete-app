// Structural validation of every data file against the package's own rules.
// (Full JSON Schema validation happens in CI with ajv; this keeps `npm run validate` dependency-free.)
import { readFileSync, readdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";

const here = dirname(fileURLToPath(import.meta.url));
const dataDir = join(here, "..", "data");
let failures = 0;

for (const file of readdirSync(dataDir).filter((f) => f.endsWith(".json"))) {
  const data = JSON.parse(readFileSync(join(dataDir, file), "utf8"));
  const fail = (msg) => { console.error(`FAIL ${file}: ${msg}`); failures++; };

  for (const key of ["package", "package_version", "tax_year", "citation", "income_tax", "acc_earners_levy", "student_loan", "gst", "provisional_tax"]) {
    if (!(key in data)) fail(`missing required key "${key}"`);
  }
  if (data.citation && (!data.citation.source || !Array.isArray(data.citation.pages) || data.citation.pages.length === 0)) {
    fail("citation needs source and at least one page");
  }
  for (const p of data.citation?.pages ?? []) {
    if (!p.url?.startsWith("https://")) fail(`citation page missing https url: ${p.topic}`);
  }
  const brackets = data.income_tax?.brackets ?? [];
  let prev = -1;
  for (const b of brackets) {
    if (b.from_cents <= prev) fail(`brackets not ascending at ${b.from_cents}`);
    if (b.rate <= 0 || b.rate > 1) fail(`bad rate ${b.rate}`);
    prev = b.to_cents ?? Infinity;
  }
  if (brackets[brackets.length - 1]?.to_cents !== null) fail("last bracket must be open-ended (to_cents: null)");
  if (data.gst?.registration_threshold_cents !== 6000000) fail("GST registration threshold must be $60,000 (6000000 cents)");
  console.log(`ok   ${file} (tax year ${data.tax_year})`);
}

process.exit(failures ? 1 : 0);
