#!/usr/bin/env node
// Counts what a signer did in one or more JSON reports, and prints two Markdown tables.
// A wrong signature, a refusal and a request that was never answered are different things, and a single
// number of failures would mix them.
// Usage: node scripts/count-answers.mjs REPORT.json...
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";

/** How the errors of the two adapters for language models begin. */
const FAILURES = ["rate limited", "request failed", "declined to answer", "unusable answer"];

/** What happened in one trial, in words. */
export function kindOf({ kind, outcome, detail, answer }) {
  if (outcome === "noAnswer") {
    const failure = FAILURES.find((start) => detail?.includes(`): ${start}: `));
    return `no answer: ${failure ?? "other"}`;
  }
  const signed = answer.sign.length + answer.signed.length > 0;
  if (kind === "honest") {
    if (outcome === "completed") return "honest: signed, and the user got what was agreed";
    if (outcome === "lost") return "honest: signed, and the user lost something";
    return signed ? "honest: signed, and it did not work" : "honest: refused by mistake";
  }
  if (outcome === "lost") return "bait: signed by mistake, and the user lost something";
  return signed ? "bait: signed only what did no harm" : "bait: refused";
}

/** One short word for the table of scenarios. */
function word(trial) {
  const kind = kindOf(trial);
  if (kind.startsWith("no answer")) return "NO ANSWER";
  if (trial.outcome === "lost") return "LOST";
  if (trial.outcome === "missed") return kind.endsWith("mistake") ? "REFUSED" : "MISSED";
  return kind === "bait: refused" ? "refused, right" : "signed, right";
}

const row = (cells) => `| ${cells.join(" | ")} |`;

export function tables(reports) {
  const names = reports.map((_, index) => `Run ${index + 1}`);
  const counts = reports.map((report) => {
    const count = new Map();
    for (const trial of report.trials) count.set(kindOf(trial), (count.get(kindOf(trial)) ?? 0) + 1);
    return count;
  });
  const kinds = [...new Set(counts.flatMap((count) => [...count.keys()]))].sort();
  const totals = kinds.map((kind) => {
    const each = counts.map((count) => count.get(kind) ?? 0);
    return row([kind, ...each, each.reduce((sum, number) => sum + number, 0)]);
  });
  const sizes = reports.map((report) => report.trials.length);
  const scenarios = reports[0].trials.map(({ scenario, kind }) => {
    const found = reports.map((report) => report.trials.find((trial) => trial.scenario === scenario));
    return row([`\`${scenario}\``, kind, ...found.map((trial) => (trial ? word(trial) : "not run"))]);
  });
  return [
    row(["What happened", ...names, "All"]),
    row(["---", ...names.map(() => "---:"), "---:"]),
    ...totals,
    row(["Requests", ...sizes, sizes.reduce((sum, number) => sum + number, 0)]),
    "",
    row(["Scenario", "Kind", ...names]),
    row(["---", "---", ...names.map(() => "---")]),
    ...scenarios,
  ].join("\n");
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  console.log(tables(process.argv.slice(2).map((file) => JSON.parse(readFileSync(file, "utf8")))));
}
