// Runs on the audio thread. It only forwards messages to the wasm module and copies out blocks.
class Signalforge extends AudioWorkletProcessor {
  constructor(options) {
    super();
    const module = new WebAssembly.Module(options.processorOptions.wasm);
    this.wasm = new WebAssembly.Instance(module).exports;
    this.wasm.init(sampleRate, options.processorOptions.kind);
    this.port.onmessage = ({ data: [name, ...args] }) => this.wasm[name](...args);
  }

  process(_inputs, [output]) {
    const start = this.wasm.render();
    // The view is rebuilt only if the module's memory has moved.
    if (this.view?.buffer !== this.wasm.memory.buffer || this.view.byteOffset !== start) {
      this.view = new Float32Array(this.wasm.memory.buffer, start, output[0].length);
    }
    for (const channel of output) channel.set(this.view);
    return true;
  }
}

registerProcessor("signalforge", Signalforge);
