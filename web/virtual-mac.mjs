// The Macs at GitHub draw with a real graphics card, but through a virtual one ("Apple Paravirtual
// device") that does two things wrong. Found by tidy-puffin-45; nobody's own Mac needs this.

// Runs in the page, before the game.
const mend = () => {
  // 1. What's drawn indirectly never gets its first instance: without this word, the game draws directly.
  const broken = 'indirect-first-instance';
  const features = GPUSupportedFeatures.prototype;
  const { has, values } = features;
  const rest = function* () {
    for (const name of values.call(this)) if (name !== broken) yield name;
  };
  features.has = function (name) { return name !== broken && has.call(this, name); };
  features.forEach = function (each, self) {
    for (const name of rest.call(this)) each.call(self, name, name, this);
  };
  features.values = features.keys = features[Symbol.iterator] = rest;

  // 2. Of the number of the first corner it keeps 16 bits. So that number is always 0 here, and the
  // buffers begin further along instead.
  const strides = new WeakMap();
  const passes = new WeakMap();
  const of = pass => {
    if (!passes.has(pass)) passes.set(pass, { buffers: [] });
    return passes.get(pass);
  };
  for (const name of ['createRenderPipeline', 'createRenderPipelineAsync']) {
    const make = GPUDevice.prototype[name];
    GPUDevice.prototype[name] = function (how) {
      const keep = made => {
        strides.set(made, [...how.vertex.buffers ?? []].map(buffer => buffer?.arrayStride ?? 0));
        return made;
      };
      const made = make.call(this, how);
      return made.then ? made.then(keep) : keep(made);
    };
  }
  const pass = GPURenderPassEncoder.prototype;
  const { setPipeline, setVertexBuffer, drawIndexed } = pass;
  pass.setPipeline = function (pipeline) {
    of(this).pipeline = pipeline;
    return setPipeline.call(this, pipeline);
  };
  pass.setVertexBuffer = function (slot, buffer, from = 0, size) {
    of(this).buffers[slot] = [buffer, from, size];
    return setVertexBuffer.call(this, slot, buffer, from, size);
  };
  pass.drawIndexed = function (count, instances = 1, first = 0, corner = 0, instance = 0) {
    const { pipeline, buffers } = of(this);
    const moved = corner > 0 ? strides.get(pipeline) ?? [] : [];
    moved.forEach((stride, slot) => {
      const [buffer, from] = buffers[slot] ?? [];
      if (buffer && stride) setVertexBuffer.call(this, slot, buffer, from + corner * stride);
    });
    drawIndexed.call(this, count, instances, first, moved.length ? 0 : corner, instance);
    moved.forEach((stride, slot) => {
      if (buffers[slot]?.[0] && stride) setVertexBuffer.call(this, slot, ...buffers[slot]);
    });
  };
};

/** For `Page.addScriptToEvaluateOnNewDocument`. */
export const source = `(${mend})()`;

/** What Chrome needs to draw with it. */
export const FLAGS = [
  '--use-angle=metal', '--enable-gpu', '--ignore-gpu-blocklist', '--enable-unsafe-webgpu',
  '--use-mock-keychain', '--no-first-run', '--mute-audio',
];
