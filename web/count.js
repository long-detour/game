// Runs inside the page, before the game. It gives the game a clock on which every frame is exactly
// a sixtieth of a second later, so that two builds draw the very same moments, and counts what each
// frame asks of the graphics card. Most of it isn't really drawn: on a computer without a graphics
// card that takes minutes and says little.
//
// `solid` and `blended` are pixels painted, one over the other, in whole pictures. To count them,
// every `every`th frame plays the game's own render passes once more, into a picture of ours, with
// a shader that only adds 1 to each pixel it touches.
(function count({ from, every }) {
  const real = performance.now.bind(performance);
  const next = window.requestAnimationFrame.bind(window);
  const began = Date.now();
  let frame = 0;
  // The page's frames before the game's first picture. How many there are depends on how fast it
  // loaded, so everything is counted from there: `from` is the same moment of the drive every time.
  let loading = Infinity;
  let painting = false;

  // ---- The clock

  let queue = [];
  let ids = 0;
  // Waits there until somebody asks for more.
  let limit = from;
  let reached = () => {};
  const fresh = () => ({ draws: 0, triangles: 0, groups: 0, bytes: 0, buffers: 0, anew: 0 });
  let now = fresh();
  let answers = [];
  let wrong = null;
  const log = [];

  performance.now = () => frame * 1000 / 60;
  Date.now = () => began + frame * 1000 / 60;
  window.requestAnimationFrame = f => { queue.push([++ids, f]); return ids; };
  window.cancelAnimationFrame = id => { queue = queue.filter(([i]) => i !== id); };

  async function tick() {
    const played = () => (loading < Infinity ? frame - loading : 0);
    if (played() < limit && queue.length) {
      frame += 1;
      painting = played() > from && played() % every === 0;
      if (painting) {
        Object.assign(now, { solid: 0, blended: 0 });
        for (const depth of depths.values()) depth.used = false;
      }
      const before = real();
      const due = queue;
      queue = [];
      for (const [, f] of due) f(performance.now());
      now.ms = real() - before;
      const mine = now;
      now = fresh();
      if (loading === Infinity && mine.draws > 0) loading = frame - 1;
      if (loading < Infinity) log.push(mine);
      // What the card worked out itself comes back a little later.
      const waiting = answers;
      answers = [];
      await Promise.all(waiting.map(answer => answer(mine))).catch(({ message }) => { wrong ??= message; });
      if (played() === limit) reached();
    }
    // Then there's nothing to wait for any more.
    if (wrong) reached();
    next(tick);
  }
  next(tick);

  /** Goes on to a frame and returns what the frames after `from` asked for. */
  window.countUntil = until => new Promise(done => {
    limit = until;
    reached = () => done(JSON.stringify({ log: log.slice(from), wrong }));
  });

  /** How far it is, to tell slow from stuck. */
  window.countSoFar = () => ({ frame, waiting: queue.length, wrong });

  // ---- Listening to the game

  const own = new Map();
  /** `heard` gets what the game passed, what it got back, and the object it asked. */
  const listen = (kind, name, heard) => {
    const theirs = kind.prototype[name];
    own.set(`${kind.name}.${name}`, theirs);
    kind.prototype[name] = function (...a) {
      const result = theirs.apply(this, a);
      heard(a, result, this);
      return result;
    };
  };
  const call = (kind, name, object, ...a) => (own.get(`${kind.name}.${name}`) ?? kind.prototype[name]).apply(object, a);

  let device;
  const textures = new WeakMap();
  const views = new WeakMap();
  const pipelines = new WeakMap();

  const DEVICE = GPUDevice;
  const adapterAsk = GPUAdapter.prototype.requestDevice;
  GPUAdapter.prototype.requestDevice = async function (...a) {
    device = await adapterAsk.apply(this, a);
    device.addEventListener('uncapturederror', ({ error }) => { wrong ??= error.message; });
    device.lost.then(({ message }) => { wrong ??= `the graphics card was lost: ${message}`; });
    return device;
  };

  // A mesh takes more than this, and what the engine makes for its own numbers nearly always less: of
  // 11 buffers a frame at mile 4, 4 were smaller than 2 kB, none between that and 4 kB, 7 larger.
  const LARGE = 4096;
  // Indirect draws keep their numbers in a buffer, and we want to read it.
  const makeBuffer = DEVICE.prototype.createBuffer;
  DEVICE.prototype.createBuffer = function (what) {
    now.anew += 1;
    if (what.size >= LARGE) now.buffers += 1;
    if (what.mappedAtCreation) now.bytes += what.size;
    const indirect = what.usage & GPUBufferUsage.INDIRECT;
    return makeBuffer.call(this, indirect ? { ...what, usage: what.usage | GPUBufferUsage.COPY_SRC } : what);
  };
  listen(GPUQueue, 'writeBuffer', ([, , data, start = 0, size]) => {
    const unit = data.BYTES_PER_ELEMENT ?? 1;
    now.bytes += size === undefined ? data.byteLength - start * unit : size * unit;
  });
  listen(GPUQueue, 'writeTexture', ([, data]) => { now.bytes += data.byteLength; });
  listen(DEVICE, 'createTexture', ([what], texture) => textures.set(texture, what));
  listen(GPUTexture, 'createView', ([what], view, texture) => {
    views.set(view, { texture, level: what?.baseMipLevel ?? 0, format: what?.format ?? texture.format });
  });
  listen(GPUComputePassEncoder, 'dispatchWorkgroups', ([x, y = 1, z = 1]) => { now.groups += x * y * z; });

  // ---- The counting pipelines

  const COUNTING = '@fragment fn count() -> @location(0) vec4f { return vec4f(1.0); }';
  const FORMAT = 'rgba16float';
  let counting;

  /** The game's pipeline with the counting shader behind its vertices. */
  function twinOf({ what, twin }, pipeline) {
    if (twin) return twin;
    counting ??= call(DEVICE, 'createShaderModule', device, { code: COUNTING });
    const add = { srcFactor: 'one', dstFactor: 'one', operation: 'add' };
    const blended = what.fragment.targets.some(target => target?.blend);
    const made = call(DEVICE, 'createRenderPipeline', device, {
      layout: what.layout,
      vertex: what.vertex,
      primitive: what.primitive,
      depthStencil: what.depthStencil,
      fragment: {
        module: counting,
        targets: [{
          format: FORMAT,
          blend: { color: add, alpha: add },
          writeMask: blended ? GPUColorWrite.GREEN : GPUColorWrite.RED,
        }],
      },
    });
    pipelines.get(pipeline).twin = made;
    return made;
  }
  listen(DEVICE, 'createRenderPipeline', ([what], pipeline) => pipelines.set(pipeline, { what }));
  const makeLater = DEVICE.prototype.createRenderPipelineAsync;
  DEVICE.prototype.createRenderPipelineAsync = async function (what) {
    const pipeline = await makeLater.call(this, what);
    pipelines.set(pipeline, { what });
    return pipeline;
  };

  // ---- The passes

  const passes = new WeakMap();
  const triangles = (pipeline, corners) => {
    const shape = pipelines.get(pipeline)?.what.primitive?.topology ?? 'triangle-list';
    if (shape === 'triangle-list') return corners / 3;
    return shape === 'triangle-strip' ? Math.max(0, corners - 2) : 0;
  };

  /** Reads what the card worked out for an indirect draw, and adds its triangles. */
  function askTriangles(encoder, pipeline, buffer, offset) {
    const copy = makeBuffer.call(device, { size: 8, usage: GPUBufferUsage.COPY_DST | GPUBufferUsage.MAP_READ });
    call(GPUCommandEncoder, 'copyBufferToBuffer', encoder, buffer, offset, copy, 0, 8);
    answers.push(async mine => {
      await copy.mapAsync(GPUMapMode.READ);
      const [corners, copies] = new Uint32Array(copy.getMappedRange());
      mine.triangles += triangles(pipeline, corners) * copies;
      copy.destroy();
    });
  }

  const PASS = GPURenderPassEncoder;
  const DRAWS = ['draw', 'drawIndexed', 'drawIndirect', 'drawIndexedIndirect'];
  const SETTINGS = [
    'setPipeline', 'setBindGroup', 'setVertexBuffer', 'setIndexBuffer', 'setViewport',
    'setScissorRect', 'setStencilReference', 'setBlendConstant',
  ];
  // The game's own pass is left empty; a counted frame needs its commands for the counting one.
  for (const name of [...SETTINGS, ...DRAWS]) {
    own.set(`${PASS.name}.${name}`, PASS.prototype[name]);
    PASS.prototype[name] = function (...a) {
      const pass = passes.get(this);
      if (name === 'setPipeline') [pass.pipeline] = a;
      if (name === 'setBindGroup' && a[2]) a[2] = Array.from(a[2]).slice(a[3] ?? 0, a[4] ? (a[3] ?? 0) + a[4] : undefined);
      if (painting) pass.commands.push([name, name === 'setBindGroup' ? a.slice(0, 3) : a]);
      if (!DRAWS.includes(name)) return;
      now.draws += 1;
      if (name.endsWith('Indirect')) pass.indirect.push([pass.pipeline, ...a]);
      else now.triangles += triangles(pass.pipeline, a[0]) * (a[1] ?? 1);
    };
  }
  PASS.prototype.executeBundles = () => { wrong ??= 'count.js knows no render bundles yet'; };

  listen(GPUCommandEncoder, 'beginRenderPass', ([what], pass, encoder) => {
    passes.set(pass, { what, encoder, commands: [], indirect: [], pipeline: null });
  });
  listen(PASS, 'end', (_, __, ended) => {
    const pass = passes.get(ended);
    if (frame - loading > from) for (const [pipeline, buffer, offset] of pass.indirect) askTriangles(pass.encoder, pipeline, buffer, offset);
    if (painting && pass.commands.length) paint(pass);
  });

  // ---- The pixels

  const depths = new Map();
  const sizeOf = view => {
    // The page's own picture comes without a view, or from the canvas.
    const { texture, level } = view instanceof GPUTexture ? { texture: view, level: 0 } : views.get(view);
    return [Math.max(1, texture.width >> level), Math.max(1, texture.height >> level)];
  };

  /** Our depth for one of the game's: it lasts as long as the game's does, over several passes. */
  function depthFor(attachment, [width, height]) {
    const theirs = views.get(attachment.view) ?? { texture: attachment.view, format: attachment.view.format };
    if (!depths.has(theirs.texture)) {
      const texture = call(DEVICE, 'createTexture', device, {
        size: [width, height], format: theirs.texture.format, usage: GPUTextureUsage.RENDER_ATTACHMENT,
      });
      depths.set(theirs.texture, { texture, used: false });
    }
    const mine = depths.get(theirs.texture);
    const first = !mine.used;
    mine.used = true;
    const depth = { ...attachment, view: call(GPUTexture, 'createView', mine.texture) };
    if (!first || attachment.depthReadOnly) return depth;
    return { ...depth, depthLoadOp: 'clear', depthClearValue: attachment.depthClearValue ?? 0 };
  }

  function paint({ what, encoder, commands }) {
    const colour = [...what.colorAttachments].find(Boolean);
    // A shadow map paints no picture.
    if (!colour) return;
    const size = sizeOf(colour.view);
    const target = call(DEVICE, 'createTexture', device, {
      size, format: FORMAT, usage: GPUTextureUsage.RENDER_ATTACHMENT | GPUTextureUsage.COPY_SRC,
    });
    const pass = call(GPUCommandEncoder, 'beginRenderPass', encoder, {
      colorAttachments: [{
        view: call(GPUTexture, 'createView', target), loadOp: 'clear', storeOp: 'store', clearValue: [0, 0, 0, 0],
      }],
      depthStencilAttachment: what.depthStencilAttachment && depthFor(what.depthStencilAttachment, size),
    });
    for (const [name, a] of commands) {
      const values = name === 'setPipeline' ? [twinOf(pipelines.get(a[0]), a[0])] : a;
      call(PASS, name, pass, ...values);
    }
    call(PASS, 'end', pass);
    readBack(encoder, target, size);
  }

  /** Adds up a counting picture once the card has made it. */
  function readBack(encoder, target, [width, height]) {
    const row = Math.ceil(width * 8 / 256) * 256;
    const buffer = makeBuffer.call(device, {
      size: row * height, usage: GPUBufferUsage.COPY_DST | GPUBufferUsage.MAP_READ,
    });
    call(GPUCommandEncoder, 'copyTextureToBuffer', encoder, { texture: target }, { buffer, bytesPerRow: row }, [width, height]);
    answers.push(async mine => {
      await buffer.mapAsync(GPUMapMode.READ);
      const { width: across, height: down } = document.querySelector('canvas');
      const halves = new Uint16Array(buffer.getMappedRange());
      let [solid, blended] = [0, 0];
      for (let y = 0; y < height; y += 1) {
        for (let i = y * row / 2, end = i + width * 4; i < end; i += 4) {
          solid += whole(halves[i]);
          blended += whole(halves[i + 1]);
        }
      }
      mine.solid += solid / (across * down);
      mine.blended += blended / (across * down);
      buffer.destroy();
      target.destroy();
    });
  }

  /** A half float that holds a whole number. */
  const whole = half => (half ? 2 ** ((half >> 10) - 15) * (1 + (half & 1023) / 1024) : 0);
})
