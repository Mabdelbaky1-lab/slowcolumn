// The page's side of the engine. One worker for each question, so that "stop" always works: the worker is simply ended.
//
//   const question = askEngine(file, { show: 'names' }, (part) => bar.value = part);
//   const { report } = await question.answer;      // the JSON of report.schema.json
//   question.stop();                               // answer becomes { report: null }
const PROGRAMS = { file: 0, unknown: 1, older: 2, 2016: 2, 2019: 10417, 2021: 14332, 2024: 17932, 365: 3, mac: 4 };

function engineWith(moduleBytes, workerText) {
  const module = WebAssembly.compile(moduleBytes);
  // A worker from a blob address is bound by the rules (Content-Security-Policy) of this page: it cannot send anything either.
  const address = URL.createObjectURL(new Blob([workerText], { type: 'text/javascript' }));
  const ask = (file, { show = 'names', cores = navigator.hardwareConcurrency || 1, program = 'file', prices = '' } = {}, tell = () => {}) => {
    const worker = new Worker(address);
    let end;
    const answer = new Promise((ok) => {
      end = (x) => { worker.terminate(); ok(x); };
      // The browser does not start the worker or does not know this kind of module: an answer like every other mistake, so nobody waits for ever.
      const fail = (e) => end({ report: { format: 'sheet-cost-report/1', problem: { code: 'stopped', place: 'browser' } }, trap: String(e?.message ?? e) });
      worker.onerror = fail;
      const send = (file, given) => module.then((module) => worker.postMessage({ module, file, show, cores, program: PROGRAMS[program], prices }, given)).catch(fail);
      // The worker may not read the file (Safari, page opened from the disk): then this side reads it. If nobody can, the file is not there any more.
      const bytes = () => file.arrayBuffer().then((b) => send(b, [b]), () => end({ report: { format: 'sheet-cost-report/1', problem: { code: 'read_failed', place: '' } } }));
      worker.onmessage = ({ data }) => ('report' in data ? end(data) : data.bytes ? bytes() : tell(data.part));
      send(file);
    });
    return { answer, stop: () => end({ report: null }) };
  };
  ask.ready = module; // the page says "still loading" until then
  return ask;
}
