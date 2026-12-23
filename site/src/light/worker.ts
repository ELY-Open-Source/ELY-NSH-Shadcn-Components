import wasm from "./spectra.wasm?url";

/** What the page tells a tracer: who it is, what stands in the light, the beams, the part of the page to look at, or a buffer to fill again. */
export type Order =
  | { kind: "start"; seed: number; rays: number }
  | { kind: "shapes" | "beams"; numbers: Float32Array }
  | { kind: "view"; x: number; y: number; width: number; height: number }
  | { kind: "buffer"; buffer: ArrayBuffer }
  | { kind: "run"; on: boolean };

/** What a tracer answers: the colors once, then segments over and over. */
export type Answer = { kind: "palette"; palette: Float32Array } | { kind: "segments"; buffer: ArrayBuffer; count: number; rays: number };

interface Exports {
  memory: WebAssembly.Memory;
  start(seed: number): void;
  input(length: number): number;
  shapes(): void;
  beams(): void;
  view(x: number, y: number, width: number, height: number): void;
  trace(rays: number): number;
  segments(): number;
  palette(): number;
}

/** The bytes of a segment. */
const SEGMENT = 12;
const NANOMETERS = 360;
const BUFFERS = 2;

/** What a worker has of its global scope here; the types of workers and of pages cannot stand in one program. */
const scope = self as unknown as { postMessage(message: Answer, transfer: Transferable[]): void; onmessage: (event: MessageEvent<Order>) => void };
const answer = (message: Answer, transfer: Transferable[]) => scope.postMessage(message, transfer);

// A rejection would stay in here; thrown, it reaches the page as an error of the worker.
addEventListener("unhandledrejection", ({ reason }) => {
  throw reason;
});

const loaded = WebAssembly.instantiateStreaming(fetch(wasm)).then(({ instance }) => instance.exports as unknown as Exports);
const free: ArrayBuffer[] = [];
let rays = 0;
let lit = false;
let running = true;

/** Fills every free buffer with the light of the scene as it is now. */
function work(tracer: Exports) {
  while (running && lit && free.length > 0) {
    const count = tracer.trace(rays);
    let buffer = free.pop()!;
    if (buffer.byteLength < count * SEGMENT) buffer = new ArrayBuffer(count * SEGMENT * 1.25);
    new Uint8Array(buffer).set(new Uint8Array(tracer.memory.buffer, tracer.segments(), count * SEGMENT));
    answer({ kind: "segments", buffer, count, rays }, [buffer]);
  }
}

scope.onmessage = async ({ data }) => {
  const tracer = await loaded;
  switch (data.kind) {
    case "start":
      tracer.start(data.seed);
      rays = data.rays;
      for (let i = 0; i < BUFFERS; i++) free.push(new ArrayBuffer(rays * SEGMENT * 8));
      answer({ kind: "palette", palette: new Float32Array(tracer.memory.buffer, tracer.palette(), NANOMETERS * 3).slice() }, []);
      break;
    case "shapes":
    case "beams": {
      const at = tracer.input(data.numbers.length);
      new Float32Array(tracer.memory.buffer, at, data.numbers.length).set(data.numbers);
      tracer[data.kind]();
      if (data.kind === "beams") lit = data.numbers.length > 0;
      break;
    }
    case "view":
      tracer.view(data.x, data.y, data.width, data.height);
      break;
    case "buffer":
      free.push(data.buffer);
      break;
    case "run":
      running = data.on;
  }
  work(tracer);
};
