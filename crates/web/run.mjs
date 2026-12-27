// The web module with the options of the command line program, so that every proof can be repeated with it:
//   node crates/web/run.mjs engine_web.wasm FILE [--json] [--show bare|names|formulas] [--cores N] [--program 365|...] [--prices FILE] [--time]
import { openSync, readSync, fstatSync, readFileSync, writeSync } from 'node:fs';
import { availableParallelism } from 'node:os';
const PROGRAMS = { unknown: 1, older: 2, 2016: 2, 2019: 10417, 2021: 14332, 2024: 17932, 365: 3 };
const [module, path, ...rest] = process.argv.slice(2);
const o = { show: 'bare', cores: availableParallelism(), program: 0, prices: '' };
while (rest.length) {
  const k = rest.shift();
  if (k === '--show') o.show = rest.shift();
  else if (k === '--cores') o.cores = Number(rest.shift());
  else if (k === '--program') o.program = PROGRAMS[rest.shift()];
  else if (k === '--prices') o.prices = readFileSync(rest.shift());
  else if (k === '--time') o.time = true;
}
const file = openSync(path), size = fstatSync(file).size;
let memory;
// A place in the memory of the module. A 32-bit module gives it as a signed number: above 2 GB it would be below zero. A 64-bit module gives a BigInt.
const place = (x) => (typeof x === 'bigint' ? Number(x) : x >>> 0);
const page = {
  file_bytes(at, to, bytes) {
    const out = new Uint8Array(memory.buffer, place(to), place(bytes));
    for (let n = 0; n < out.length;) { const k = readSync(file, out, n, out.length - n, at + n); if (!k) return 1; n += k; }
    return 0;
  },
  go_on: () => 1,
};
const t0 = performance.now();
const { exports: e } = (await WebAssembly.instantiate(readFileSync(module), { page, env: page })).instance;
memory = e.memory;
if (o.prices.length) {
  const to = place(e.prices(o.prices.length)); // first ask, then look at the memory: the call can make it larger
  new Uint8Array(memory.buffer, to, o.prices.length).set(o.prices);
}
const t1 = performance.now();
const show = ['bare', 'names', 'formulas'].indexOf(o.show); // or a number, for the proof that asks what must not be answered
const code = e.ask(size, show < 0 ? Number(o.show) : show, o.cores, o.program);
const t2 = performance.now();
if (o.time) process.stderr.write(`${((t2 - t1) / 1000).toFixed(3)} s, start ${(t1 - t0).toFixed(0)} ms, memory ${(memory.buffer.byteLength / 1048576).toFixed(1)} MB\n`);
if (code !== 2) {
  const from = place(e.answer()), bytes = place(e.answer_bytes());
  const text = Buffer.from(memory.buffer, from, bytes);
  for (let n = 0; n < text.length;) { try { n += writeSync(1, text, n); } catch (x) { if (x.code !== 'EAGAIN') throw x; } }
  writeSync(1, '\n');
}
process.exitCode = code ? 2 : 0; // as the command does: 0 read, 2 not read or a wrong table of prices
