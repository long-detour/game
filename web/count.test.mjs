// Whether count.js counts right: a small scene whose numbers one can work out by hand.
// node web/count.test.mjs     needs what shot.mjs needs
import assert from 'node:assert/strict';
import { mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { open, serve, wait } from './browser.mjs';

/** Every frame, on 64x64 pixels: solid all over, solid hidden behind it, and twice half blended. */
async function scene() {
  const canvas = document.querySelector('canvas');
  // On a busy computer the first answer can be that there is none.
  let adapter = null;
  for (let i = 0; i < 3 && !adapter; i += 1) adapter = await navigator.gpu.requestAdapter();
  const device = await adapter.requestDevice();
  const context = canvas.getContext('webgpu');
  const format = 'rgba8unorm';
  context.configure({ device, format });
  const module = device.createShaderModule({
    code: `
      @vertex fn vertex(@builtin(vertex_index) i: u32, @builtin(instance_index) part: u32) -> @builtin(position) vec4f {
        let corner = vec2f(f32(i & 1u), f32(i >> 1u));
        // 0: near, 1: far behind it, 2 and 3: the left half, nearest.
        let wide = select(1.0, 0.5, part > 1u);
        let depth = select(select(0.5, 0.9, part == 1u), 0.1, part > 1u);
        return vec4f(corner.x * 2.0 * wide - 1.0, corner.y * 2.0 - 1.0, depth, 1.0);
      }
      @fragment fn fragment() -> @location(0) vec4f { return vec4f(0.5); }`,
  });
  const pipeline = blend => device.createRenderPipeline({
    layout: 'auto',
    vertex: { module },
    fragment: { module, targets: [{ format, blend }] },
    primitive: { topology: 'triangle-strip' },
    depthStencil: { format: 'depth32float', depthWriteEnabled: !blend, depthCompare: 'less' },
  });
  const over = { srcFactor: 'src-alpha', dstFactor: 'one-minus-src-alpha' };
  const [solid, blended] = [pipeline(), pipeline({ color: over, alpha: over })];
  const depth = device.createTexture({ size: [64, 64], format: 'depth32float', usage: GPUTextureUsage.RENDER_ATTACHMENT });
  const { INDIRECT, COPY_DST } = GPUBufferUsage;
  requestAnimationFrame(function draw() {
    requestAnimationFrame(draw);
    // Two buffers a frame, a large one that stays empty, and one of 16 bytes: four corners, two copies from the second on.
    const asked = device.createBuffer({ size: 16, usage: INDIRECT | COPY_DST });
    device.createBuffer({ size: 4096, usage: COPY_DST });
    device.queue.writeBuffer(asked, 0, new Uint32Array([4, 2, 0, 0]));
    const encoder = device.createCommandEncoder();
    const pass = encoder.beginRenderPass({
      colorAttachments: [{ view: context.getCurrentTexture().createView(), loadOp: 'clear', storeOp: 'store' }],
      depthStencilAttachment: { view: depth.createView(), depthLoadOp: 'clear', depthClearValue: 1, depthStoreOp: 'store' },
    });
    pass.setPipeline(solid);
    pass.drawIndirect(asked, 0);
    pass.setPipeline(blended);
    pass.draw(4, 2, 0, 2);
    pass.end();
    device.queue.submit([encoder.finish()]);
  });
}

const folder = await mkdtemp(join(tmpdir(), 'count-'));
await writeFile(join(folder, 'index.html'), `<canvas width="64" height="64"></canvas><script>(${scene})()</script>`);
const { address, stop } = await serve(folder);
// A much smaller page counts as hidden, and gets no frames.
const browser = await open(960, 540);
const counter = await readFile(new URL('count.js', import.meta.url), 'utf8');
await browser.call('Page.addScriptToEvaluateOnNewDocument', { source: `${counter}({ from: 5, every: 5 })` });
await browser.call('Page.navigate', { url: address });
await wait(1);
const { log, wrong } = JSON.parse(await browser.evaluate('countUntil(20)'));
await browser.close();
stop();
await rm(folder, { recursive: true });

assert.equal(wrong, null);
assert.equal(log.length, 15);
for (const { draws, triangles, bytes, buffers, anew } of log) {
  assert.deepEqual({ draws, triangles, bytes, buffers, anew }, { draws: 2, triangles: 8, bytes: 16, buffers: 1, anew: 2 });
}
const painted = log.filter(frame => frame.solid !== undefined);
assert.equal(painted.length, 3);
for (const { solid, blended } of painted) assert.deepEqual({ solid, blended }, { solid: 1, blended: 1 });
console.log('count: all good');
process.exit(0);
