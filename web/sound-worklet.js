// Runs on the browser's sound thread: asks crates/sound for 128 samples at a time.
registerProcessor('car', class extends AudioWorkletProcessor {
  constructor({ processorOptions: { bytes } }) {
    super();
    this.car = new WebAssembly.Instance(new WebAssembly.Module(bytes), {}).exports;
    this.car._initialize?.();
    this.car.start(sampleRate);
    // [which of crates/sound's functions, its numbers...]
    this.port.onmessage = ({ data: [name, ...numbers] }) => {
      if (name === 'fit') this.fit(new Uint8Array(numbers[0]), numbers[1]);
      else this.car[name](...numbers);
    };
  }

  /** An engine's loops, see crates/sound/src/revs.rs. */
  fit(file, v8) {
    const at = this.car.room(file.length);
    new Uint8Array(this.car.memory.buffer, at, file.length).set(file);
    this.car.engine(v8);
  }

  process(_, [[left, right]]) {
    const at = this.car.render(left.length);
    left.set(new Float32Array(this.car.memory.buffer, at, left.length));
    // The right side lies 1024 samples on (MOST in crates/sound/src/web.rs).
    right?.set(new Float32Array(this.car.memory.buffer, at + 4096, left.length));
    return true;
  }
});
