// Runs on the browser's sound thread: asks crates/sound for 128 samples at a time.
registerProcessor('car', class extends AudioWorkletProcessor {
  constructor({ processorOptions: { bytes } }) {
    super();
    this.car = new WebAssembly.Instance(new WebAssembly.Module(bytes), {}).exports;
    this.car._initialize?.();
    this.car.start(sampleRate);
    // [which of crates/sound's functions, its numbers...]
    this.port.onmessage = ({ data: [name, ...numbers] }) => this.car[name](...numbers);
  }

  process(_, [[left, right]]) {
    const at = this.car.render(left.length);
    left.set(new Float32Array(this.car.memory.buffer, at, left.length));
    // The right side lies 1024 samples on (MOST in crates/sound/src/web.rs).
    right?.set(new Float32Array(this.car.memory.buffer, at + 4096, left.length));
    return true;
  }
});
