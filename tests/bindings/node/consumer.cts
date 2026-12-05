// §FS-distribution.3.2.3 — typed require conditions select the CJS declaration.
import api = require('grund-cli');
const result: Promise<api.CheckResult> = api.check('./repo');
// @ts-expect-error enum checking must also hold in CJS
api.listSizes({ units: ['characters'] });
// @ts-expect-error data never exposes a live native iterator
result.snapshot;
async function consume() {
  const report = await result;
  const errors: readonly api.Finding[] = report.report.errors;
  // @ts-expect-error readonly TS result
  report.runCautions = [];
  // §FS-distribution.3.2.2: the CJS size entry carries the same readonly `endLine`.
  const entry: api.SizeEntry = (await api.listSizes({ units: ['lines'] })).entries[0]!;
  const endLine: number = entry.endLine;
  return [errors, endLine] as const;
}
void consume;
