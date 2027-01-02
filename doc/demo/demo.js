// The controls, keyboard and plots. All the sound is computed by the wasm module.
// The worklet and the module are fetched with this script's own version, so that they match it.
const here = (name) => new URL(name + new URL(import.meta.url).search, import.meta.url);

// Computer keys for one and a half octaves from middle C, as on a piano.
const KEYS = ["a", "w", "s", "e", "d", "f", "t", "g", "y", "h", "u", "j", "k", "o", "l", "p", ";"];
const BLACK = new Set([1, 3, 6, 8, 10]);

const keyboards = [];
let loading;
/** One audio context and one copy of the module for the page, made on the first click. */
function load() {
  loading ??= (async () => {
    const context = new AudioContext({ latencyHint: "interactive" });
    const [wasm] = await Promise.all([
      fetch(here("signalforge.wasm")).then((r) => {
        if (!r.ok) throw new Error(`signalforge.wasm: ${r.status}`);
        return r.arrayBuffer();
      }),
      context.audioWorklet.addModule(here("worklet.js")),
    ]);
    const { instance } = await WebAssembly.instantiate(wasm);
    return { context, wasm, maths: instance.exports };
  })();
  return loading;
}

async function connect(kind) {
  const { context, wasm, maths } = await load();
  await context.resume();
  const node = new AudioWorkletNode(context, "signalforge", {
    outputChannelCount: [2],
    processorOptions: { wasm, kind },
  });
  const analyser = new AnalyserNode(context, { fftSize: 8192, smoothingTimeConstant: 0.5 });
  // Ahead of the plots, so that they show what is heard.
  const output = new GainNode(context);
  node.connect(output).connect(analyser).connect(context.destination);
  return { context, node, output, analyser, maths, send: (...message) => node.port.postMessage(message) };
}

function canvas(parent, label) {
  const figure = document.createElement("figure");
  const element = document.createElement("canvas");
  element.width = 640;
  element.height = 160;
  element.setAttribute("aria-label", label);
  const caption = document.createElement("figcaption");
  caption.textContent = label;
  figure.append(element, caption);
  parent.append(figure);
  return element.getContext("2d");
}

/** Draws the waveform and spectrum, and leaves the loudest sample on the element. */
function plot(root, audio, top, marks) {
  const scope = canvas(root, "Waveform");
  const spectrum = canvas(root, `Spectrum, 0 to ${top / 1000} kHz, 80 dB from top to bottom`);
  const wave = new Float32Array(audio.analyser.fftSize);
  const levels = new Float32Array(audio.analyser.frequencyBinCount);
  const draw = () => {
    requestAnimationFrame(draw);
    audio.analyser.getFloatTimeDomainData(wave);
    audio.analyser.getFloatFrequencyData(levels);
    const colour = getComputedStyle(root).color;
    for (const c of [scope, spectrum]) {
      c.clearRect(0, 0, c.canvas.width, c.canvas.height);
      c.strokeStyle = c.fillStyle = colour;
    }
    let peak = 0;
    for (const x of wave) peak = Math.max(peak, Math.abs(x));
    root.dataset.peak = peak;

    // Start the trace at an upward zero crossing, so that a steady tone stands still.
    let from = 1;
    while (from < wave.length / 2 && !(wave[from - 1] < 0 && wave[from] >= 0)) from++;
    scope.beginPath();
    for (let x = 0; x < scope.canvas.width; x++) {
      const y = (0.5 - wave[from + x * 2] * 0.8) * scope.canvas.height;
      x ? scope.lineTo(x, y) : scope.moveTo(x, y);
    }
    scope.stroke();

    const { width, height } = spectrum.canvas;
    const hzPerBin = audio.context.sampleRate / audio.analyser.fftSize;
    spectrum.beginPath();
    for (let x = 0; x < width; x++) {
      const bin = Math.round((x / width) * (top / hzPerBin));
      const y = Math.min(height, (-levels[bin] / 80) * height);
      x ? spectrum.lineTo(x, y) : spectrum.moveTo(x, y);
    }
    spectrum.stroke();
    for (const [hz, amplitude] of marks()) {
      // The analyser's Blackman window reads a sine of amplitude A as 0.21 A.
      const y = (-20 * Math.log10(0.21 * amplitude) / 80) * height;
      if (y < height) spectrum.fillRect((hz / top) * width - 3, y - 3, 6, 6);
    }
  };
  draw();
}

function sliders(root, apply) {
  for (const input of root.querySelectorAll("input[type=range]")) {
    const output = input.parentElement.querySelector("output");
    const show = () => (output.value = input.value);
    input.addEventListener("input", () => {
      show();
      apply(input);
    });
    show();
  }
}

/** Whether a key press belongs to something being typed into, such as the book's search. */
const typing = (event) =>
  event.target.closest?.("input:not([type=range], [type=checkbox]), textarea, select");

/** Three octaves of keys from `first`; the computer keys start an octave above it. */
function keyboard(root, audio, first) {
  const board = document.createElement("div");
  board.className = "keys";
  const buttons = new Map();
  const down = (note, velocity) => {
    audio.send("note_on", note, velocity);
    buttons.get(note).classList.add("down");
  };
  const up = (note) => {
    audio.send("note_off", note);
    buttons.get(note).classList.remove("down");
  };
  // While ticked, a key pressed stays down until it or another is pressed.
  const hold = root.querySelector("input.hold");
  const release = () => {
    for (const [note, key] of buttons) if (key.classList.contains("down")) up(note);
  };
  hold?.addEventListener("change", release);
  for (let note = first; note <= first + 36; note++) {
    const key = document.createElement("button");
    key.type = "button";
    key.className = BLACK.has(note % 12) ? "black" : "white";
    key.setAttribute("aria-label", `note ${note}`);
    key.addEventListener("pointerdown", (event) => {
      const box = key.getBoundingClientRect();
      if (hold?.checked) {
        const was = key.classList.contains("down");
        release();
        if (was) return;
      }
      // Lower on the key is harder, so that velocity can be played with a mouse.
      down(note, 0.25 + 0.75 * Math.min(1, Math.max(0, (event.clientY - box.top) / box.height)));
      key.setPointerCapture(event.pointerId);
    });
    for (const type of ["pointerup", "pointercancel"]) key.addEventListener(type, () => hold?.checked || up(note));
    buttons.set(note, key);
    board.append(key);
  }
  root.append(board);

  keyboards.push(root);
  keyboards.active = root;
  root.addEventListener("pointerdown", () => (keyboards.active = root));
  const held = new Map();
  // Captured on the window, ahead of mdBook's own shortcuts (s opens its search).
  addEventListener(
    "keydown",
    (event) => {
      const index = KEYS.indexOf(event.key.toLowerCase());
      if (keyboards.active !== root || index < 0 || typing(event) || event.ctrlKey || event.metaKey || event.altKey) return;
      event.preventDefault();
      event.stopPropagation();
      if (!event.repeat && !held.has(event.code)) {
        held.set(event.code, first + 12 + index);
        down(first + 12 + index, 0.7);
      }
    },
    true,
  );
  addEventListener("keyup", (event) => {
    if (held.has(event.code)) up(held.get(event.code));
    held.delete(event.code);
  });
  addEventListener("blur", () => {
    for (const note of buttons.keys()) up(note);
    held.clear();
  });
}

// The number is the one `init` takes in crates/web.
const instruments = {
  piano: { kind: 0, top: 8000, first: 48 },
  "fm-bench": { kind: 1, top: 4000, bench: fmLines },
  bass: { kind: 2, top: 4000, first: 36 },
  "filter-bench": { kind: 3, top: 4000, bench: filterLines },
  acid: { kind: 4, top: 4000, bench: () => [], grid: sequencer },
  pad: { kind: 5, top: 4000, first: 48 },
  organ: { kind: 6, top: 4000, first: 48 },
  guitar: { kind: 8, top: 8000, first: 40 },
  overdrive: { kind: 9, top: 8000, first: 40 },
  "overdrive-bench": { kind: 10, top: 8000, bench: () => [] },
  tweed: { kind: 11, top: 8000, first: 40 },
  // The same rig with its source set to the test tone.
  "tweed-bench": { kind: 11, top: 8000, bench: () => [], preset: [[2, 4]] },
  bassman: { kind: 12, top: 8000, first: 40 },
  jtm45: { kind: 13, top: 8000, first: 40 },
  plexi: { kind: 14, top: 8000, first: 40 },
  chime: { kind: 15, top: 8000, first: 40 },
  "chime-bench": { kind: 15, top: 8000, bench: () => [], preset: [[2, 4]] },
  "bassman-bench": { kind: 12, top: 8000, bench: () => [], preset: [[2, 4]] },
  b15: { kind: 17, top: 4000, first: 28 },
  "b15-bench": { kind: 17, top: 4000, bench: () => [], preset: [[2, 4]] },
  svt: { kind: 18, top: 4000, first: 28 },
  "svt-bench": { kind: 18, top: 4000, bench: () => [], preset: [[2, 4]] },
  gk: { kind: 19, top: 8000, first: 28 },
  "gk-bench": { kind: 19, top: 8000, bench: () => [], preset: [[2, 4]] },
  blackface: { kind: 20, top: 8000, first: 40 },
  "blackface-bench": { kind: 20, top: 8000, bench: () => [], preset: [[2, 4], [15, 0]] },
  jcm800: { kind: 21, top: 8000, first: 40 },
  "jcm800-bench": { kind: 21, top: 8000, first: 40, bench: () => [], preset: [[2, 4]] },
  jc120: { kind: 22, top: 8000, first: 40 },
  "jc120-bench": { kind: 22, top: 8000, first: 40, bench: () => [], preset: [[2, 4], [19, 0]] },
  voice: { kind: 23, top: 4000, first: 43, pad: vowelPad },
  talkbox: { kind: 23, top: 4000, first: 40, pad: vowelPad, preset: [[8, 1]] },
  tract: { kind: 24, top: 4000, first: 43, pad: tubePad },
  vocoder: { kind: 25, top: 8000, first: 36 },
  pedals: { kind: 26, top: 8000, first: 40 },
  "fuzz-bench": { kind: 27, top: 8000, bench: () => [] },
  echobox: { kind: 28, top: 8000, first: 40 },
  rhodes: { kind: 29, top: 4000, first: 48 },
  clavinet: { kind: 30, top: 8000, first: 36 },
  clarinet: { kind: 31, top: 8000, first: 48 },
  flute: { kind: 32, top: 8000, first: 60 },
  violin: { kind: 33, top: 8000, first: 55 },
  woodwinds: { kind: 34, top: 8000, first: 60 },
  brass: { kind: 34, top: 8000, first: 48 },
  strings: { kind: 34, top: 8000, first: 48 },
  percussion: { kind: 34, top: 12000, first: 60 },
  ensemble: { kind: 35, top: 8000, pad: stagePicture, keys: false },
  // The small tweed, through whatever speaker is measured.
  measure: { kind: 11, top: 8000, first: 40, pad: measureSpeaker },
  chain: { kind: 16, top: 8000, first: 40 },
  drums: { kind: 7, top: 16000, bench: () => [], grid: drumGrid },
};

// First and second formant of each vowel, as in crates/dsp/src/voice.rs.
const VOWELS = { ee: [270, 2290], eh: [530, 1840], ah: [730, 1090], aw: [570, 840], oo: [300, 870] };

/**
 * A vowel chart to drag on: the second formant runs from high on the left to low on the right,
 * and the first from low at the top to high at the bottom. That puts the vowels roughly where
 * the tongue is for each, seen from the side.
 */
function vowelPad(root) {
  const [f1, f2] = [0, 1].map((n) => root.querySelector(`input[data-control="${n}"]`));
  const c = canvas(root, "Vowel pad: drag to change the vowel");
  const element = c.canvas;
  element.height = 320;
  element.className = "pad";
  // 0 to 1 across and down, on logarithmic scales, from each formant's range.
  const along = (input, hz) => Math.log(hz / input.min) / Math.log(input.max / input.min);
  const at = (input, place) => input.min * (input.max / input.min) ** Math.min(1, Math.max(0, place));
  const spot = (a, b) => [(1 - along(f2, b)) * element.width, along(f1, a) * element.height];
  const draw = () => {
    c.clearRect(0, 0, element.width, element.height);
    c.fillStyle = c.strokeStyle = getComputedStyle(root).color;
    c.font = "24px sans-serif";
    c.textAlign = "center";
    c.textBaseline = "middle";
    for (const [name, [a, b]] of Object.entries(VOWELS)) c.fillText(name, ...spot(a, b));
    c.beginPath();
    c.arc(...spot(f1.value, f2.value), 22, 0, 2 * Math.PI);
    c.stroke();
  };
  const move = (event) => {
    const box = element.getBoundingClientRect();
    f1.value = Math.round(at(f1, (event.clientY - box.top) / box.height));
    f2.value = Math.round(at(f2, 1 - (event.clientX - box.left) / box.width));
    for (const input of [f1, f2]) input.dispatchEvent(new Event("input"));
  };
  element.addEventListener("pointerdown", (event) => {
    element.setPointerCapture(event.pointerId);
    move(event);
  });
  element.addEventListener("pointermove", (event) => element.hasPointerCapture(event.pointerId) && move(event));
  for (const input of [f1, f2]) input.addEventListener("input", draw);
  draw();
}

/**
 * A faint side view of a head, facing right, with the tube bent to where it lies in one: up the
 * throat from the vocal folds, then along the mouth to the lips. The back of the throat and the
 * roof of the mouth stay put, and the tongue moves towards them where the tube is narrow. It is
 * a sketch to find one's way by, not anybody's anatomy.
 */
function mouthPicture(root, places) {
  const c = canvas(root, "Where the tube lies in the head: the shaded part is air, narrow where the tongue is near");
  const element = c.canvas;
  [element.height, element.className] = [420, "mouth"];
  // The fixed wall: straight up the throat, a quarter turn, straight along the roof of the mouth.
  const [throat, turn, roof] = [180, 55 * Math.PI, 180];
  const length = throat + turn + roof;
  // A point on that wall, and the direction from it across the airway.
  const wall = (s) => {
    if (s < throat) return [230, 390 - s, 1, 0];
    if (s > throat + turn) return [340 + s - throat - turn, 100, 0, 1];
    const angle = Math.PI + (s - throat) / 110;
    return [340 + 110 * Math.cos(angle), 210 + 110 * Math.sin(angle), -Math.cos(angle), -Math.sin(angle)];
  };
  // How far across the air reaches, with areas between the places as the program takes them.
  const width = (s) => {
    const at = (s / length) * (places.length - 1);
    const below = Math.min(places.length - 2, Math.floor(at));
    const [a, b] = [places[below], places[below + 1]].map((p) => Number(p.value));
    return 90 * Math.sqrt((a + (at - below) * (b - a)) / Number(places[0].max));
  };
  const point = (s, across) => {
    const [x, y, dx, dy] = wall(s);
    return [x + dx * across, y + dy * across];
  };
  const path = (points) => {
    c.beginPath();
    points.forEach(([x, y], i) => c[i ? "lineTo" : "moveTo"](x, y));
  };
  const draw = () => {
    c.clearRect(0, 0, element.width, element.height);
    c.strokeStyle = c.fillStyle = getComputedStyle(root).color;
    const steps = [...Array(101).keys()].map((i) => (i / 100) * length);
    const fixed = steps.map((s) => point(s, 0));
    const tongue = steps.map((s) => point(s, width(s)));
    const lip = tongue.at(-1)[1];
    // The head: forehead, nose and upper lip, then lower lip, chin and neck, and the nape.
    c.globalAlpha = 0.3;
    c.lineWidth = 3;
    path([[470, 4], [505, 30], [575, 66], [530, 78], [536, 92], fixed.at(-1)]);
    c.stroke();
    path([tongue.at(-1), [538, lip + 14], [522, lip + 30], [530, 275], [505, 298], [390, 320], [360, 416]]);
    c.stroke();
    path([[190, 416], [190, 250], [140, 180], [135, 90], [180, 4]]);
    c.stroke();
    // The tongue, and the teeth it works against.
    c.globalAlpha = 0.12;
    path([...tongue, [505, 280], [360, 305], [300, 390]]);
    c.fill();
    c.globalAlpha = 0.35;
    c.fillRect(505, 100, 9, 16);
    c.fillRect(505, lip - 16, 9, 16);
    // The air.
    c.globalAlpha = 0.28;
    path([...fixed, ...tongue.toReversed()]);
    c.fill();
    c.globalAlpha = 0.8;
    path(fixed);
    c.stroke();
    path(tongue);
    c.stroke();
    // The eight places, numbered as the sliders are.
    c.font = "18px sans-serif";
    c.textAlign = "center";
    c.textBaseline = "middle";
    places.forEach((_, i) => {
      const s = (i / (places.length - 1)) * length;
      c.fillText(i + 1, ...point(s, -16));
    });
    c.globalAlpha = 0.6;
    c.fillText("roof of the mouth", 390, 62);
    c.fillText("tongue", 390, 250);
    c.fillText("lips", 580, 112);
    c.fillText("throat", 120, 290);
    c.fillText("vocal folds", 265, 408);
    c.globalAlpha = 1;
  };
  for (const p of places) p.addEventListener("input", draw);
  draw();
}

/**
 * The tube seen from the side, folds on the left and lips on the right. Drag up or down anywhere
 * to widen or narrow it there. Controls 0 to 7 are its areas at eight places.
 */
function tubePad(root) {
  const places = [...Array(8).keys()].map((n) => root.querySelector(`input[data-control="${n}"]`));
  mouthPicture(root, places);
  const c = canvas(root, "The tube, from the folds (left) to the lips (right): drag to reshape it");
  const element = c.canvas;
  element.height = 240;
  element.className = "tube";
  const middle = element.height / 2;
  const widest = Math.sqrt(Number(places[0].max));
  const x = (i) => ((i + 0.5) / places.length) * element.width;
  // Height goes as the width of a round tube does: the square root of its area.
  const half = (input) => (Math.sqrt(input.value) / widest) * (middle - 4);
  const draw = () => {
    c.clearRect(0, 0, element.width, element.height);
    c.strokeStyle = c.fillStyle = getComputedStyle(root).color;
    c.lineWidth = 3;
    for (const side of [-1, 1]) {
      c.beginPath();
      places.forEach((p, i) => c[i ? "lineTo" : "moveTo"](x(i), middle + side * half(p)));
      c.stroke();
      places.forEach((p, i) => c.fillRect(x(i) - 6, middle + side * half(p) - 6, 12, 12));
    }
  };
  const move = (event) => {
    const box = element.getBoundingClientRect();
    const i = Math.floor(((event.clientX - box.left) / box.width) * places.length);
    const place = places[Math.min(places.length - 1, Math.max(0, i))];
    const off = Math.abs((event.clientY - box.top) / box.height - 0.5) * element.height;
    place.value = ((off / (middle - 4)) * widest) ** 2;
    place.dispatchEvent(new Event("input"));
  };
  element.addEventListener("pointerdown", (event) => {
    element.setPointerCapture(event.pointerId);
    move(event);
  });
  element.addEventListener("pointermove", (event) => element.hasPointerCapture(event.pointerId) && move(event));
  for (const p of places) p.addEventListener("input", draw);
  const shapes = [...root.querySelectorAll("button[data-shape]")];
  const take = (button) =>
    // As numbers: a slider given " 2.3", space and all, goes to its middle instead.
    button.dataset.shape.split(",").map(Number).forEach((area, i) => {
      places[i].value = area;
      places[i].dispatchEvent(new Event("input"));
    });
  for (const button of shapes) {
    button.addEventListener("click", () => take(button));
    // A second finger, with the first on a key, makes no click.
    button.addEventListener("pointerdown", () => take(button));
  }
  // A mouse holding a key cannot also press a button, so 1 to 5 do the same.
  addEventListener("keydown", (event) => {
    const button = shapes[Number(event.key) - 1];
    if (button && !typing(event) && !event.ctrlKey && !event.metaKey && !event.altKey) take(button);
  });
  // Beside the keys, so that a phone shows both, with a way to keep a note going with no finger
  // on it.
  const row = shapes[0].parentElement;
  row.className = "shapes";
  const hold = document.createElement("label");
  const box = document.createElement("input");
  box.type = "checkbox";
  box.className = "hold";
  hold.append(box, " Hold note");
  row.append(hold);
  root.append(row);
  draw();
}

/** Where the Bessel functions say each line of the two-operator tone should be. */
function fmLines(value, { maths }) {
  const lines = new Map();
  for (let n = -20; n <= 20; n++) {
    const hz = value(1) * (1 + n * value(2));
    // A line below 0 Hz folds back with its sign flipped.
    const amplitude = 0.2 * Math.sign(hz) * maths.sideband(n, value(3));
    const at = Math.round(Math.abs(hz) * 100) / 100;
    lines.set(at, (lines.get(at) ?? 0) + amplitude);
  }
  return [...lines].map(([hz, a]) => [hz, Math.abs(a)]).filter(([hz]) => hz > 0);
}

/** A saw's harmonics, each multiplied by the filter's gain at that frequency. */
function filterLines(value, { maths, context }) {
  const lines = [];
  for (let n = 1; n * value(1) < 4000; n++) {
    const gain = maths.ladder_response(n * value(1), value(2), value(3), context.sampleRate);
    lines.push([n * value(1), (0.25 * 2 * gain) / (Math.PI * n)]);
  }
  return lines;
}

const NAMES = ["C", "C♯", "D", "D♯", "E", "F", "F♯", "G", "G♯", "A", "A♯", "B"];

/**
 * Sixteen steps, filled from `data-pattern`: a note number for each, 0 for a rest,
 * with ! for accent and ~ for slide.
 */
function sequencer(root, audio) {
  const grid = document.createElement("div");
  grid.className = "steps";
  root.dataset.pattern.trim().split(/\s+/).forEach((word, i) => {
    const cell = document.createElement("fieldset");
    const legend = document.createElement("legend");
    legend.textContent = i + 1;
    const note = document.createElement("select");
    note.setAttribute("aria-label", `step ${i + 1} note`);
    note.add(new Option("–", "0"));
    for (let n = 24; n <= 60; n++) note.add(new Option(`${NAMES[n % 12]}${Math.floor(n / 12) - 1}`, n));
    note.value = parseInt(word, 10);
    const flag = (name, mark) => {
      const label = document.createElement("label");
      const box = document.createElement("input");
      box.type = "checkbox";
      box.checked = word.includes(mark);
      label.append(box, ` ${name}`);
      return [label, box];
    };
    const [accentLabel, accent] = flag("acc", "!");
    const [slideLabel, slide] = flag("slide", "~");
    // Controls 16 and up are the steps: the note, plus 128 for accent and 256 for slide.
    const apply = () =>
      audio.send("set_control", 16 + i, Number(note.value) + 128 * accent.checked + 256 * slide.checked);
    cell.addEventListener("change", apply);
    apply();
    cell.append(legend, note, accentLabel, slideLabel);
    grid.append(cell);
  });
  root.append(grid);
}

// In the order of the bits in crates/dsp/src/drums.rs.
const DRUMS = ["kick", "snare", "closedHat", "openHat", "clap", "cowbell"];

/** A row of sixteen boxes for each drum, ticked where its `data-` pattern has an x. */
function drumGrid(root, audio) {
  const table = document.createElement("table");
  table.className = "drums";
  const boxes = DRUMS.map((drum) => {
    const name = drum.replace("Hat", " hat");
    const row = table.insertRow();
    row.insertCell().textContent = name;
    return [...Array(16).keys()].map((i) => {
      const box = document.createElement("input");
      box.type = "checkbox";
      box.checked = root.dataset[drum]?.[i] === "x";
      box.setAttribute("aria-label", `${name}, step ${i + 1}`);
      row.insertCell().append(box);
      return box;
    });
  });
  // Controls 16 and up are the steps: one bit for each drum.
  const apply = (i) =>
    audio.send("set_control", 16 + i, boxes.reduce((sum, row, bit) => sum + (row[i].checked << bit), 0));
  for (let i = 0; i < 16; i++) apply(i);
  table.addEventListener("change", (event) => apply(event.target.closest("td").cellIndex - 1));
  root.append(table);
}

/** Plays a file from the reader's own disk into the rig. Nothing is uploaded anywhere. */
function loadRecording(root, audio) {
  const input = root.querySelector("input.recording");
  const source = root.querySelector("select[data-control]");
  input?.addEventListener("change", async () => {
    if (!input.files[0]) return;
    try {
      const sound = await audio.context.decodeAudioData(await input.files[0].arrayBuffer());
      const samples = new Float32Array(Math.min(sound.length, 60 * sound.sampleRate));
      for (let channel = 0; channel < sound.numberOfChannels; channel++) {
        const data = sound.getChannelData(channel);
        for (let i = 0; i < samples.length; i++) samples[i] += data[i] / sound.numberOfChannels;
      }
      audio.send("recording", samples);
      source.value = input.dataset.source ?? "3";
      source.dispatchEvent(new Event("change"));
    } catch (error) {
      input.setCustomValidity(`Could not read that file: ${error.message}`);
      input.reportValidity();
    }
  });
}

/** A measured cabinet from the reader's own disk, used in place of the built-in one. */
function loadImpulse(root, audio) {
  const input = root.querySelector("input.impulse");
  if (!input) return;
  const builtIn = document.createElement("button");
  builtIn.type = "button";
  builtIn.textContent = "Built-in speaker";
  builtIn.disabled = true;
  input.after(builtIn);
  input.addEventListener("change", async () => {
    if (!input.files[0]) return;
    try {
      // Decoding also brings the file to the sound card's rate.
      const sound = await audio.context.decodeAudioData(await input.files[0].arrayBuffer());
      // One microphone: mixing two would cancel some pitches. Silence before the click is cut.
      const data = sound.getChannelData(0);
      const peak = data.reduce((top, x) => Math.max(top, Math.abs(x)), 0);
      if (!(peak > 0)) throw new Error("it is silent");
      const from = data.findIndex((x) => Math.abs(x) > 0.01 * peak);
      audio.send("impulse", data.slice(from, from + 2048));
      builtIn.disabled = false;
      input.setCustomValidity("");
    } catch (error) {
      input.setCustomValidity(`Could not read that file: ${error.message}`);
      input.reportValidity();
    }
  });
  builtIn.addEventListener("click", () => {
    audio.send("impulse", new Float32Array(0));
    input.value = "";
    builtIn.disabled = true;
  });
}

/** A mono sound as a 16-bit WAV file. */
function wav(samples, rate) {
  const file = new DataView(new ArrayBuffer(44 + 2 * samples.length));
  const text = (at, word) => [...word].forEach((c, i) => file.setUint8(at + i, c.charCodeAt(0)));
  text(0, "RIFF");
  file.setUint32(4, 36 + 2 * samples.length, true);
  text(8, "WAVEfmt ");
  file.setUint32(16, 16, true);
  file.setUint16(20, 1, true);
  file.setUint16(22, 1, true);
  file.setUint32(24, rate, true);
  file.setUint32(28, 2 * rate, true);
  file.setUint16(32, 2, true);
  file.setUint16(34, 16, true);
  text(36, "data");
  file.setUint32(40, 2 * samples.length, true);
  samples.forEach((x, i) => file.setInt16(44 + 2 * i, Math.round(32767 * Math.max(-1, Math.min(1, x))), true));
  return new Blob([file], { type: "audio/wav" });
}

/** How loud a response lets each pitch through, from 30 Hz to 16 kHz, on scales of ratios. */
function drawResponse(c, response, rate, colour) {
  const { width, height } = c.canvas;
  const levels = [...Array(width / 2).keys()].map((i) => {
    const hz = 30 * (16000 / 30) ** (i / (width / 2 - 1));
    let re = 0;
    let im = 0;
    response.forEach((x, n) => {
      re += x * Math.cos((2 * Math.PI * hz * n) / rate);
      im += x * Math.sin((2 * Math.PI * hz * n) / rate);
    });
    return 10 * Math.log10(re * re + im * im + 1e-12);
  });
  const top = Math.max(...levels) + 3;
  c.clearRect(0, 0, width, height);
  c.strokeStyle = c.fillStyle = colour;
  c.font = "14px sans-serif";
  for (const hz of [100, 1000, 10000]) {
    const x = (Math.log(hz / 30) / Math.log(16000 / 30)) * width;
    c.globalAlpha = 0.25;
    c.fillRect(x, 0, 1, height);
    c.globalAlpha = 0.8;
    c.fillText(hz < 1000 ? `${hz} Hz` : `${hz / 1000} kHz`, x + 4, height - 6);
  }
  c.globalAlpha = 1;
  c.beginPath();
  // 48 dB from the top of the picture to the bottom.
  levels.forEach((db, i) => c[i ? "lineTo" : "moveTo"](2 * i, Math.min(height, ((top - db) / 48) * height)));
  c.stroke();
}

/**
 * Makes the test tone, takes a recording of it back, and hands the speaker's response to the amp
 * below. All of it happens in the browser: nothing is uploaded anywhere.
 */
function measureSpeaker(root, audio) {
  const { maths, context } = audio;
  const rate = context.sampleRate;
  // The module's memory moves when it grows, so each view is made afresh.
  const view = (at, length) => new Float32Array(maths.memory.buffer, at, length);

  const panel = document.createElement("fieldset");
  const legend = document.createElement("legend");
  legend.textContent = "Measure";
  const link = (text, name) => {
    const a = document.createElement("a");
    a.textContent = text;
    a.download = name;
    return a;
  };
  const sweep = link("1. Download the test tone", "sweep.wav");
  sweep.className = "sweep";
  const length = maths.sweep_make(rate);
  sweep.href = URL.createObjectURL(wav(view(maths.sweep_at(), length), rate));

  const label = document.createElement("label");
  const input = document.createElement("input");
  input.type = "file";
  input.accept = "audio/*,.wav";
  input.className = "sweep-recording";
  label.append("2. Your recording of it ", input);

  const button = (text, name) => {
    const b = document.createElement("button");
    b.type = "button";
    b.textContent = text;
    b.className = name;
    return b;
  };
  const pretend = button("No speaker to hand? Measure a built-in one", "pretend");
  const result = document.createElement("output");
  result.className = "result";
  const save = link("Download the response", "speaker.wav");
  save.hidden = true;
  const back = button("Back to the built-in speaker", "back");
  back.disabled = true;
  const rows = [sweep, label, pretend, result, save, back].map((part) => {
    const row = document.createElement("p");
    row.append(part);
    return row;
  });
  panel.append(legend, ...rows);
  root.append(panel);

  const picture = canvas(panel, "The speaker's response: how loud it lets each pitch through");

  const run = () => {
    const clean = maths.measure_run(rate);
    if (clean < 0) {
      result.value = "There is nothing there to measure.";
      return;
    }
    const response = view(maths.measure_response(), 2048).slice();
    audio.send("impulse", response);
    back.disabled = false;
    result.value =
      `Measured, and now in use below. The click stands ${clean.toFixed(0)} dB above what is left. ` +
      (clean < 30 ? "That is not much: check that the file is a recording of the tone, and record it louder or somewhere quieter." : "");
    const peak = response.reduce((top, x) => Math.max(top, Math.abs(x)), 1e-9);
    if (save.href) URL.revokeObjectURL(save.href);
    save.href = URL.createObjectURL(wav(response.map((x) => (0.9 * x) / peak), rate));
    save.hidden = false;
    drawResponse(picture, response, rate, getComputedStyle(root).color);
  };
  // Working it out takes a moment: let the page say so first.
  const soon = () => {
    result.value = "Working…";
    setTimeout(run, 30);
  };
  pretend.addEventListener("click", () => {
    maths.measure_pretend(rate);
    soon();
  });
  input.addEventListener("change", async () => {
    if (!input.files[0]) return;
    try {
      const sound = await context.decodeAudioData(await input.files[0].arrayBuffer());
      // One microphone: mixing two would cancel some pitches.
      const data = sound.getChannelData(0).subarray(0, 20 * rate);
      const at = maths.measure_room(data.length);
      view(at, data.length).set(data);
      soon();
    } catch (error) {
      result.value = `Could not read that file: ${error.message}`;
    }
  });
  back.addEventListener("click", () => {
    audio.send("impulse", new Float32Array(0));
    back.disabled = true;
    input.value = "";
    result.value = "The built-in speaker is back.";
  });
}

// Where each of the orchestra's instruments sits, as the module numbers them, and its family.
const SEATS = [
  [0, "piccolo", 150, 228, 0], [1, "flute", 230, 228, 0], [2, "oboe", 310, 228, 0], [3, "cor anglais", 392, 228, 0],
  [4, "clarinet", 190, 166, 0], [5, "bass clarinet", 278, 166, 0], [6, "bassoon", 368, 166, 0], [7, "contrabassoon", 466, 166, 0],
  [8, "horns", 130, 104, 1], [9, "trumpets", 248, 104, 1], [10, "trombones", 352, 104, 1], [11, "tuba", 454, 104, 1],
  [12, "violins", 130, 302, 2], [13, "violas", 392, 296, 2], [14, "cellos", 496, 302, 2], [15, "basses", 578, 246, 2], [16, "harp", 56, 246, 2],
  [17, "timpani", 100, 36, 3], [18, "snare", 180, 36, 3], [19, "bass drum", 254, 36, 3], [20, "cymbal", 332, 36, 3], [21, "tam-tam", 408, 36, 3],
  [22, "triangle", 486, 36, 3], [23, "tambourine", 572, 36, 3], [24, "glockenspiel", 568, 104, 3], [25, "xylophone", 576, 172, 3],
  [26, "marimba", 44, 104, 3], [27, "vibraphone", 48, 172, 3], [28, "bells", 30, 36, 3],
];
const FAMILY_COLOURS = ["#3a9d5d", "#d08a1e", "#b5473a", "#5a72c8"];

/** The orchestra seen from above: each player lights up as it plays. */
function stagePicture(root, audio) {
  const figure = document.createElement("figure");
  const element = document.createElement("canvas");
  element.width = 640;
  element.height = 360;
  element.className = "stage";
  element.setAttribute("aria-label", "The orchestra on its stage, each instrument lit while it plays");
  const caption = document.createElement("figcaption");
  caption.textContent = "Who is playing, seen from above. The conductor is at the front.";
  figure.append(element, caption);
  root.append(figure);
  const c = element.getContext("2d");
  const draw = (levels) => {
    const colour = getComputedStyle(root).color;
    c.clearRect(0, 0, element.width, element.height);
    c.font = "13px sans-serif";
    c.textAlign = "center";
    let playing = 0;
    for (const [number, name, x, y, family] of SEATS) {
      // A quiet player is still plainly lit.
      const level = Math.min(1, Math.sqrt(levels[number] ?? 0));
      const lit = level > 0.03;
      playing += lit;
      c.globalAlpha = lit ? 0.35 + 0.65 * level : 0.18;
      c.fillStyle = lit ? FAMILY_COLOURS[family] : colour;
      c.beginPath();
      c.arc(x, y, lit ? 9 + 9 * level : 7, 0, 2 * Math.PI);
      c.fill();
      c.globalAlpha = lit ? 1 : 0.5;
      c.fillStyle = colour;
      c.fillText(name, x, y + 31);
    }
    c.globalAlpha = 0.5;
    c.fillRect(300, 348, 40, 6);
    c.globalAlpha = 1;
    root.dataset.playing = playing;
  };
  draw([]);
  audio.node.port.onmessage = ({ data }) => draw(data);
}

/** A phrase comes round again until it is told to stop, and can then be started again. */
function playButton(root) {
  const plays = root.querySelector("select.plays");
  if (!plays) return;
  const button = document.createElement("button");
  button.type = "button";
  let last = [...plays.options].find((option) => option.value !== "0").value;
  const show = () => {
    if (plays.value !== "0") last = plays.value;
    button.textContent = plays.value === "0" ? "Start playing" : "Stop playing";
  };
  plays.addEventListener("change", show);
  button.addEventListener("click", () => {
    plays.value = plays.value === "0" ? last : "0";
    plays.dispatchEvent(new Event("change"));
  });
  plays.after(button);
  show();
}

function setUp(root, audio, { top, first, bench, grid, pad, keys = true, preset = [] }) {
  const inputs = [...root.querySelectorAll("[data-control]")];
  const apply = (input) => audio.send("set_control", Number(input.dataset.control), Number(input.value));
  sliders(root, apply);
  inputs.forEach(apply);
  for (const select of root.querySelectorAll("select[data-control]")) {
    select.addEventListener("change", () => apply(select));
  }
  for (const [control, value] of preset) audio.send("set_control", control, value);
  loadRecording(root, audio);
  loadImpulse(root, audio);
  playButton(root);
  grid?.(root, audio);
  pad?.(root, audio);
  if (!bench) {
    if (keys) keyboard(root, audio, first);
    plot(root, audio, top, () => []);
    return;
  }
  let on = true;
  const stop = document.createElement("button");
  stop.type = "button";
  const noun = grid ? "pattern" : "tone";
  stop.textContent = `Stop the ${noun}`;
  stop.addEventListener("click", () => {
    on = !on;
    stop.textContent = on ? `Stop the ${noun}` : `Play the ${noun}`;
    // A pattern has a switch of its own, and starts again from the top. A tone is muted on the
    // way out: its instrument's controls belong to the sliders.
    if (grid) audio.send("set_control", 0, Number(on));
    else audio.output.gain.setTargetAtTime(Number(on), audio.context.currentTime, 0.005);
  });
  root.append(stop);
  const value = (control) => Number(root.querySelector(`input[data-control="${control}"]`).value);
  // The squares are what theory predicts for each line.
  plot(root, audio, top, () => (on ? bench(value, audio) : []));
}

// In the order of `Hint` in crates/dsp/src/game.rs.
const HINTS = [
  "That is very close.",
  "Yours is too bright.",
  "Yours is too dark.",
  "Yours has too much bass.",
  "Yours has too little bass.",
  "Yours rings on too long.",
  "Yours dies away too soon.",
  "Yours moves too much.",
  "Yours moves too little.",
  "The tone is about right overall. Listen to the grit and the detail.",
];
/** The score that counts as a match. */
const MATCHED = 80;

/** Best scores are kept in this browser only, and nothing breaks where it will not keep them. */
const best = {
  get(round) {
    try {
      return Number(localStorage.getItem(`signalforge-best-${round}`)) || 0;
    } catch {
      return 0;
    }
  },
  set(round, score) {
    try {
      localStorage.setItem(`signalforge-best-${round}`, score);
    } catch {
      // Private windows may refuse.
    }
  },
};

/** The game renders its sounds in a worker, so that the page stays awake, and plays the result. */
async function game(root) {
  const context = new AudioContext();
  await context.resume();
  const worker = new Worker(here("game-worker.js"));
  const waiting = [];
  worker.onmessage = ({ data }) => waiting.shift().resolve(data);
  worker.onerror = (event) => waiting.shift()?.reject(new Error(event.message));
  const ask = (message) =>
    new Promise((resolve, reject) => {
      waiting.push({ resolve, reject });
      worker.postMessage(message);
    });

  const round = root.querySelector("select.round");
  const inputs = [...root.querySelectorAll("[data-control]")];
  const result = root.querySelector(".result");
  const buttons = [...root.querySelectorAll("button[data-play], button.answer")];
  const revealed = new Set();
  sliders(root, () => {});

  let playing;
  const play = (sides) => {
    playing?.stop();
    const sound = context.createBuffer(2, sides[0].length, context.sampleRate);
    // Both are brought to the same loudest sample, so that neither wins by being louder.
    const peak = sides.reduce((p, side) => side.reduce((q, x) => Math.max(q, Math.abs(x)), p), 1e-6);
    sides.forEach((side, i) => sound.copyToChannel(side.map((x) => (0.7 * x) / peak), i));
    playing = new AudioBufferSourceNode(context, { buffer: sound });
    playing.connect(context.destination);
    playing.start();
    root.dataset.peak = peak;
  };
  const scoreLine = () => {
    const top = best.get(round.value);
    return top ? ` Best here: ${top}${top >= MATCHED ? ", matched" : ""}.` : "";
  };
  const busy = (on) => buttons.forEach((b) => (b.disabled = on));

  round.addEventListener("change", () => (result.value = scoreLine().trim()));
  for (const button of root.querySelectorAll("button[data-play]")) {
    button.addEventListener("click", async () => {
      busy(true);
      result.value = "Working…";
      try {
        const settings = inputs.map((input) => [Number(input.dataset.control), Number(input.value)]);
        const at = round.value;
        const reply = await ask({ play: Number(at), rate: context.sampleRate, settings });
        play(reply.sounds[button.dataset.play === "mine" ? 1 : 0]);
        if (button.dataset.play === "mine") {
          const score = Math.round(reply.score);
          if (!revealed.has(at) && score > best.get(at)) best.set(at, score);
          result.value = `Score ${score}. ${score >= MATCHED ? "Matched! " : ""}${HINTS[reply.hint]}${scoreLine()}`;
        } else {
          result.value = `This is the target.${scoreLine()}`;
        }
      } catch (error) {
        result.value = `That did not work: ${error.message}`;
        console.error(error);
      }
      busy(false);
    });
  }
  root.querySelector("button.answer").addEventListener("click", async () => {
    busy(true);
    const controls = inputs.map((input) => Number(input.dataset.control));
    const { values } = await ask({ answer: Number(round.value), controls });
    inputs.forEach((input, i) => {
      input.value = values[i];
      input.dispatchEvent(new Event("input"));
    });
    revealed.add(round.value);
    result.value = "The controls now show the target. Scores for this round no longer count.";
    busy(false);
  });
  buttons.forEach((b) => (b.disabled = false));
  result.value = scoreLine().trim();
}

for (const input of document.querySelectorAll(".synth input[type=range]")) {
  input.parentElement.querySelector("output").value = input.value;
}

for (const root of document.querySelectorAll(".synth")) {
  const button = root.querySelector("button.start");
  button.addEventListener("click", async () => {
    button.disabled = true;
    button.textContent = "Loading…";
    try {
      if (root.classList.contains("game")) {
        await game(root);
      } else {
        const instrument = instruments[root.dataset.instrument];
        setUp(root, await connect(instrument.kind), instrument);
      }
      button.remove();
      root.dataset.ready = "true";
    } catch (error) {
      button.textContent = `Sound could not start: ${error.message}`;
      console.error(error);
    }
  });
}

// Reference recordings stay with their publisher: the player is loaded only when asked for.
for (const clip of document.querySelectorAll(".clip")) {
  const { video, start, end } = clip.dataset;
  const button = document.createElement("button");
  button.type = "button";
  button.textContent = `Play seconds ${start} to ${end} from YouTube`;
  button.addEventListener("click", () => {
    const frame = document.createElement("iframe");
    frame.src = `https://www.youtube-nocookie.com/embed/${video}?start=${start}&end=${end}&autoplay=1`;
    frame.allow = "autoplay; encrypted-media";
    frame.title = "Reference recording";
    button.replaceWith(frame);
  });
  clip.prepend(button);
}
