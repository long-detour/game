// Runs inside the page, before the game. It gives the game a clock on which every frame is exactly
// a sixtieth of a second later, so that two builds draw the very same moments, and counts what each
// frame asks of the graphics card. Nothing is really drawn: on a computer without a graphics card
// that takes minutes and says little.
//
// `solid` and `blended` are pixels painted, one over the other, in whole pictures. To count them,
// the game's own shapes are drawn once more with a shader that only adds 1 to each pixel it touches.
/* eslint-env browser */
(function count({ from, every }) {
  const real = performance.now.bind(performance);
  const next = window.requestAnimationFrame.bind(window);
  const began = Date.now();
  const GL = WebGL2RenderingContext.prototype;
  const own = {};
  let gl;
  let frame = 0;
  let painting = false;

  // ---- The clock

  let queue = [];
  let ids = 0;
  let limit = Infinity;
  let reached = () => {};
  const fresh = () => ({ draws: 0, triangles: 0, bytes: 0, buffers: 0 });
  let now = fresh();
  const log = [];

  performance.now = () => frame * 1000 / 60;
  Date.now = () => began + frame * 1000 / 60;
  window.requestAnimationFrame = f => { queue.push([++ids, f]); return ids; };
  window.cancelAnimationFrame = id => { queue = queue.filter(([i]) => i !== id); };

  function tick() {
    next(tick);
    if (frame >= limit || !queue.length) return;
    frame += 1;
    painting = frame > from && frame % every === 0;
    const before = real();
    const due = queue;
    queue = [];
    for (const [, f] of due) f(performance.now());
    now.ms = real() - before;
    if (painting && gl) Object.assign(now, painted());
    log.push(now);
    now = fresh();
    if (frame === limit) reached();
  }
  next(tick);

  /** Goes on to a frame and returns what the frames after `from` asked for. */
  window.countUntil = until => new Promise(done => {
    limit = until;
    reached = () => done(JSON.stringify({ log: log.slice(from), wrong }));
  });

  // ---- The pixels

  const COUNTING = `#version 300 es
    precision highp float;
    layout(location = 0) out vec4 count;
    void main() { count = vec4(1.0); }`;
  const call = (name, ...a) => own[name].apply(gl, a);
  const ask = name => call('getParameter', gl[name]);
  const targets = new Map();
  let program = null;
  let view = [0, 0, 0, 0];
  let wrong = null;

  /** A picture to count in, one for each size the game draws at. Its depth is the game's. */
  function targetFor(width, height) {
    const key = `${width}x${height}`;
    if (targets.has(key)) return targets.get(key);
    call('getExtension', 'EXT_color_buffer_float');
    const bound = [ask('TEXTURE_BINDING_2D'), ask('RENDERBUFFER_BINDING'), ask('DRAW_FRAMEBUFFER_BINDING')];
    const [frameBuffer, colour, depth] = [call('createFramebuffer'), call('createTexture'), call('createRenderbuffer')];
    call('bindTexture', gl.TEXTURE_2D, colour);
    call('texStorage2D', gl.TEXTURE_2D, 1, gl.RGBA16F, width, height);
    call('bindRenderbuffer', gl.RENDERBUFFER, depth);
    call('renderbufferStorage', gl.RENDERBUFFER, gl.DEPTH_COMPONENT32F, width, height);
    call('bindFramebuffer', gl.DRAW_FRAMEBUFFER, frameBuffer);
    call('framebufferTexture2D', gl.DRAW_FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, colour, 0);
    call('framebufferRenderbuffer', gl.DRAW_FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.RENDERBUFFER, depth);
    if (call('checkFramebufferStatus', gl.DRAW_FRAMEBUFFER) !== gl.FRAMEBUFFER_COMPLETE) wrong = `no picture of ${key}`;
    call('bindTexture', gl.TEXTURE_2D, bound[0]);
    call('bindRenderbuffer', gl.RENDERBUFFER, bound[1]);
    call('bindFramebuffer', gl.DRAW_FRAMEBUFFER, bound[2]);
    const target = { width, height, frameBuffer, used: false };
    targets.set(key, target);
    return target;
  }

  /** The game's vertex shader with the counting one behind it. */
  function twinOf(game) {
    if (game.twin) return game.twin;
    const twin = call('createProgram');
    const shader = call('createShader', gl.FRAGMENT_SHADER);
    call('shaderSource', shader, COUNTING);
    call('compileShader', shader);
    call('attachShader', twin, game.vertexShader);
    call('attachShader', twin, shader);
    for (const [index, name] of game.inputs ?? []) call('bindAttribLocation', twin, index, name);
    call('linkProgram', twin);
    if (!call('getProgramParameter', twin, gl.LINK_STATUS)) wrong = call('getProgramInfoLog', twin);
    for (const [name, binding] of game.blocks ?? []) {
      const index = call('getUniformBlockIndex', twin, name);
      if (index !== gl.INVALID_INDEX) call('uniformBlockBinding', twin, index, binding);
    }
    twin.places = new Map();
    game.twin = twin;
    return twin;
  }

  function useTwin(game) {
    const twin = twinOf(game);
    call('useProgram', twin);
    for (const [name, [set, values]] of game.values ?? []) {
      if (!twin.places.has(name)) twin.places.set(name, call('getUniformLocation', twin, name));
      const place = twin.places.get(name);
      if (place) call(set, place, ...values);
    }
  }

  /** Whether the game draws colours now, and not a shadow map. */
  function inColour() {
    if (!ask('DRAW_FRAMEBUFFER_BINDING')) return true;
    const type = gl.FRAMEBUFFER_ATTACHMENT_OBJECT_TYPE;
    return call('getFramebufferAttachmentParameter', gl.DRAW_FRAMEBUFFER, gl.COLOR_ATTACHMENT0, type) !== gl.NONE;
  }

  /** Does something with everything drawn into `target`, and puts the game's settings back. */
  function inside(target, act) {
    const frameBuffer = ask('DRAW_FRAMEBUFFER_BINDING');
    const mask = ask('COLOR_WRITEMASK');
    call('bindFramebuffer', gl.DRAW_FRAMEBUFFER, target.frameBuffer);
    act();
    call('colorMask', ...mask);
    call('bindFramebuffer', gl.DRAW_FRAMEBUFFER, frameBuffer);
  }

  function wipe({ colour, depth }) {
    const cut = call('isEnabled', gl.SCISSOR_TEST);
    const depthMask = ask('DEPTH_WRITEMASK');
    call('disable', gl.SCISSOR_TEST);
    call('depthMask', true);
    call('colorMask', true, true, true, true);
    if (colour) call('clearBufferfv', gl.COLOR, 0, [0, 0, 0, 0]);
    if (depth !== undefined) call('clearBufferfv', gl.DEPTH, 0, [depth]);
    call('depthMask', depthMask);
    if (cut) call('enable', gl.SCISSOR_TEST);
  }

  const BLENDING = ['BLEND_SRC_RGB', 'BLEND_DST_RGB', 'BLEND_SRC_ALPHA', 'BLEND_DST_ALPHA'];

  /** Red counts what's painted solid, green what's blended over it. */
  function paint(draw) {
    const [x, y, width, height] = view;
    if (!program || !width || !height || !inColour()) return;
    const target = targetFor(x + width, y + height);
    const blended = call('isEnabled', gl.BLEND);
    const how = BLENDING.map(ask);
    const equations = [ask('BLEND_EQUATION_RGB'), ask('BLEND_EQUATION_ALPHA')];
    inside(target, () => {
      if (!target.used) wipe({ colour: true });
      target.used = true;
      useTwin(program);
      call('enable', gl.BLEND);
      call('blendFunc', gl.ONE, gl.ONE);
      call('blendEquation', gl.FUNC_ADD);
      call('colorMask', !blended, blended, false, false);
      draw();
      call('blendFuncSeparate', ...how);
      call('blendEquationSeparate', ...equations);
      if (!blended) call('disable', gl.BLEND);
      call('useProgram', program);
    });
  }

  function clearDepth(depth) {
    const [x, y, width, height] = view;
    if (!painting || !width || !inColour()) return;
    inside(targetFor(x + width, y + height), () => wipe({ depth }));
  }

  /** How many whole pictures were painted in this frame. */
  function painted() {
    const [frameBuffer, buffer] = [ask('READ_FRAMEBUFFER_BINDING'), ask('PIXEL_PACK_BUFFER_BINDING')];
    call('bindBuffer', gl.PIXEL_PACK_BUFFER, null);
    let [solid, blended] = [0, 0];
    for (const target of targets.values()) {
      if (!target.used) continue;
      target.used = false;
      const pixels = new Float32Array(target.width * target.height * 4);
      call('bindFramebuffer', gl.READ_FRAMEBUFFER, target.frameBuffer);
      call('readPixels', 0, 0, target.width, target.height, gl.RGBA, gl.FLOAT, pixels);
      for (let i = 0; i < pixels.length; i += 4) {
        solid += pixels[i];
        blended += pixels[i + 1];
      }
    }
    call('bindFramebuffer', gl.READ_FRAMEBUFFER, frameBuffer);
    call('bindBuffer', gl.PIXEL_PACK_BUFFER, buffer);
    const picture = gl.canvas.width * gl.canvas.height;
    return { solid: solid / picture, blended: blended / picture };
  }

  // ---- Listening to the game

  for (const [name, { value }] of Object.entries(Object.getOwnPropertyDescriptors(GL))) {
    if (typeof value === 'function') own[name] = value;
  }
  /** `heard` gets what the game passed and got back. */
  const listen = (name, heard) => {
    GL[name] = function (...a) {
      gl ??= this;
      const result = own[name].apply(this, a);
      heard(a, result);
      return result;
    };
  };
  const instead = (name, act) => {
    GL[name] = function (...a) {
      gl ??= this;
      act(a);
    };
  };

  const triangles = (mode, corners) => (mode === gl.TRIANGLES ? corners / 3 : Math.max(0, corners - 2));
  const draw = (name, corners, copies) => instead(name, a => {
    now.draws += 1;
    now.triangles += triangles(a[0], a[corners]) * (copies ? a[copies] : 1);
    if (painting) paint(() => call(name, ...a));
  });
  draw('drawElements', 1);
  draw('drawArrays', 2);
  draw('drawElementsInstanced', 1, 4);
  draw('drawArraysInstanced', 2, 3);
  for (const name of ['clear', 'blitFramebuffer', 'clearBufferiv', 'clearBufferuiv']) instead(name, () => {});
  instead('clearBufferfv', ([what, , values]) => { if (what === gl.DEPTH) clearDepth(values[0]); });
  instead('clearBufferfi', ([, , depth]) => clearDepth(depth));

  const sent = (data, length) => {
    now.bytes += length ? length * (data.BYTES_PER_ELEMENT ?? 1) : data?.byteLength ?? 0;
  };
  listen('bufferData', ([, data, , , length]) => {
    now.buffers += 1;
    if (typeof data !== 'number') sent(data, length);
  });
  listen('bufferSubData', ([, , data, , length]) => sent(data, length));
  for (const name of ['texSubImage2D', 'texSubImage3D']) listen(name, a => sent(a.findLast(x => x?.byteLength)));

  // What a twin needs to know about the game's program.
  const kept = (object, name) => (object[name] ??= new Map());
  listen('createShader', ([kind], shader) => { shader.kind = kind; });
  listen('attachShader', ([p, shader]) => { if (shader.kind === gl.VERTEX_SHADER) p.vertexShader = shader; });
  instead('deleteShader', () => {});
  listen('bindAttribLocation', ([p, index, name]) => kept(p, 'inputs').set(index, name));
  listen('uniformBlockBinding', ([p, index, binding]) => {
    kept(p, 'blocks').set(call('getActiveUniformBlockName', p, index), binding);
  });
  listen('getUniformLocation', ([p, name], place) => { if (place) Object.assign(place, { p, name }); });
  for (const name of Object.keys(own).filter(n => /^uniform(\d|Matrix)/.test(n))) {
    listen(name, ([place, ...values]) => { if (place) kept(place.p, 'values').set(place.name, [name, values]); });
  }
  listen('useProgram', ([p]) => { program = p; });
  listen('viewport', a => { view = a; });
})
