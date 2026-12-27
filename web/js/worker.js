// Runs inside a worker of the browser. It gets one message with the file and the module, and sends { part } (0 to 1) while it works and { report } at the end.
// The engine can call two functions, and both stand here: `file_bytes` gives it bytes of the file, `go_on` tells how far it is. Neither sends anything anywhere.
'use strict';
const PIECE = 1 << 20;
// A place in the memory of the module. A 32-bit module gives it as a signed number: above 2 GB it would be below zero. A 64-bit module gives a BigInt.
const place = (x) => (typeof x === 'bigint' ? Number(x) : x >>> 0);

onmessage = async ({ data: { module, file, show, cores, program, prices } }) => {
  const reader = new FileReaderSync();
  // Safari does not let a worker read a file when the page itself was opened from the disk. Then the page reads it and sends the bytes: `file` is an ArrayBuffer the second time.
  const whole = file instanceof ArrayBuffer ? new Uint8Array(file) : null;
  if (!whole) try { reader.readAsArrayBuffer(file.slice(0, 1)); } catch { return postMessage({ bytes: true }); }
  let engine, memory, piece = new Uint8Array(0), from = 0, told = 0;
  const page = {
    file_bytes(at, to, bytes) {
      try {
        const out = new Uint8Array(memory.buffer, place(to), place(bytes));
        if (whole) { out.set(whole.subarray(at, at + out.length)); return at + out.length > whole.length ? 1 : 0; }
        for (let n = 0; n < out.length;) {
          const here = at + n;
          if (here < from || here >= from + piece.length) {
            piece = new Uint8Array(reader.readAsArrayBuffer(file.slice(here, here + PIECE)));
            from = here;
            if (!piece.length) return 1;
          }
          const some = piece.subarray(here - from, here - from + out.length - n);
          out.set(some, n);
          n += some.length;
        }
        return 0;
      } catch {
        return 1; // The file was moved, or its network drive is gone.
      }
    },
    go_on(part) {
      const now = performance.now();
      if (now - told > 60) {
        told = now;
        postMessage({ part });
      }
      return 1;
    },
  };
  let report;
  try {
    engine = (await WebAssembly.instantiate(module, { page, env: page })).exports;
    memory = engine.memory;
    if (prices) {
      const text = new TextEncoder().encode(prices);
      const to = place(engine.prices(text.length)); // first ask, then look at the memory: the call can make it larger
      new Uint8Array(memory.buffer, to, text.length).set(text);
    }
    const code = engine.ask(whole ? whole.length : file.size, ['bare', 'names', 'formulas'].indexOf(show), cores, program);
    if (code === 2) throw new Error('the table of prices is wrong');
    const from = place(engine.answer()), bytes = place(engine.answer_bytes());
    report = JSON.parse(new TextDecoder().decode(new Uint8Array(memory.buffer, from, bytes)));
    postMessage({ report, memory: memory.buffer.byteLength });
  } catch (e) {
    // A trap: no memory left, or a mistake in the engine. Then there is a clear reason and never an answer that is half right.
    const place = engine?.memory_is_full() ? 'memory' : e instanceof WebAssembly.RuntimeError ? 'engine' : 'browser';
    postMessage({ report: { format: 'sheet-cost-report/1', problem: { code: 'stopped', place } }, trap: String(e) });
  }
};
