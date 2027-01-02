// How long the graphics card needs for each step of a frame, by the step's name: for `time` lines in
// `web/look.mjs`. Only for comparing what was measured in one run, on one computer.

// Runs in the page, before the game. Every step writes down when it begins and ends.
const watch = () => {
  const MOST = 64;
  const ask = GPUAdapter.prototype.requestDevice;
  let device, stamps, there;
  const free = [];
  const all = { frames: 0, steps: {}, whole: [] };
  let names = [];
  window.passes_ = { all, on: false };
  GPUAdapter.prototype.requestDevice = async function (what = {}) {
    const can = this.features.has('timestamp-query');
    const features = [...new Set([...what.requiredFeatures ?? [], ...can ? ['timestamp-query'] : []])];
    const made = await ask.call(this, { ...what, requiredFeatures: features });
    window.passes_.can = can;
    if (can) {
      device = made;
      stamps = made.createQuerySet({ type: 'timestamp', count: MOST * 2 });
      there = made.createBuffer({ size: MOST * 16, usage: GPUBufferUsage.QUERY_RESOLVE | GPUBufferUsage.COPY_SRC });
      for (let i = 0; i < 6; i += 1) {
        free.push(made.createBuffer({ size: MOST * 16, usage: GPUBufferUsage.MAP_READ | GPUBufferUsage.COPY_DST }));
      }
    }
    return made;
  };
  for (const begin of ['beginRenderPass', 'beginComputePass']) {
    const really = GPUCommandEncoder.prototype[begin];
    GPUCommandEncoder.prototype[begin] = function (what = {}) {
      if (!window.passes_.on || !device || names.length === MOST || what.timestampWrites) return really.call(this, what);
      const first = names.length * 2;
      const view = what.colorAttachments?.find(one => one)?.view ?? what.depthStencilAttachment?.view;
      names.push(`${what.label || begin}${view?.label ? ` (${view.label})` : ''}`);
      return really.call(this, { ...what, timestampWrites: { querySet: stamps, beginningOfPassWriteIndex: first, endOfPassWriteIndex: first + 1 } });
    };
  }
  let last;
  const tick = now => {
    requestAnimationFrame(tick);
    const mine = names;
    names = [];
    if (window.passes_.on && last) all.whole.push(now - last);
    last = now;
    const buffer = mine.length && free.pop();
    if (!buffer) return;
    const encoder = device.createCommandEncoder();
    encoder.resolveQuerySet(stamps, 0, mine.length * 2, there, 0);
    encoder.copyBufferToBuffer(there, 0, buffer, 0, mine.length * 16);
    device.queue.submit([encoder.finish()]);
    buffer.mapAsync(GPUMapMode.READ).then(() => {
      const times = new BigUint64Array(buffer.getMappedRange(0, mine.length * 16));
      const sums = {};
      mine.forEach((name, i) => {
        const ms = Number(times[i * 2 + 1] - times[i * 2]) / 1e6;
        if (ms >= 0 && ms < 1000) sums[name] = (sums[name] ?? 0) + ms;
      });
      for (const [name, ms] of Object.entries(sums)) (all.steps[name] ??= []).push(ms);
      all.frames += 1;
      buffer.unmap();
      free.push(buffer);
    }, () => {});
  };
  requestAnimationFrame(tick);
};

/** For `Page.addScriptToEvaluateOnNewDocument`. */
export const source = `(${watch})()`;

const middle = all => [...all].sort((a, b) => a - b)[Math.floor(all.length / 2)];

/** Starts counting, and after so many seconds says the middle of each step. */
export async function passes(browser, wait, seconds) {
  await browser.evaluate('passes_.all.steps = {}, passes_.all.whole = [], passes_.all.frames = 0, passes_.on = true');
  await wait(seconds);
  const { all, can } = JSON.parse(await browser.evaluate('passes_.on = false, JSON.stringify(passes_)'));
  const steps = Object.fromEntries(Object.entries(all.steps).map(([name, ms]) => [name, middle(ms)]));
  return { can, frames: all.frames, whole: middle(all.whole), steps };
}

/** A table: a row for each step, a column for each name, of each the middle of all rounds. */
export function table(rounds) {
  const names = [...new Set(rounds.map(({ name }) => name))];
  const of = (name, get) => {
    const all = rounds.filter(round => round.name === name).map(get).filter(ms => ms !== undefined);
    return all.length ? middle(all) : undefined;
  };
  const row = (title, get) => [title, ...names.map(name => of(name, get)?.toFixed(2) ?? '-')];
  const steps = [...new Set(rounds.flatMap(round => Object.keys(round.steps)))];
  const most = step => Math.max(...names.map(name => of(name, round => round.steps[step]) ?? 0));
  const lines = [
    ['ms, the middle', ...names],
    row('a whole frame, without a limit', ({ whole }) => whole),
    row('all steps', round => Object.values(round.steps).reduce((sum, ms) => sum + ms, 0)),
    ...steps.sort((a, b) => most(b) - most(a)).map(step => row(step, round => round.steps[step])),
  ];
  return lines.map(([title, ...ms]) => title.slice(0, 60).padEnd(62) + ms.map(one => one.padStart(14)).join('')).join('\n');
}
