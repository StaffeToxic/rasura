// Talks to the WebAssembly module: arguments in, one per line; JSON out. See src/wasm.rs.

const LENGTH = { nfe: 44, boleto: 47, conta: 48 };

export async function load(source) {
  const { instance } = await WebAssembly.instantiate(await source, {});
  const wasm = instance.exports;
  return function run(args, now = Date.now()) {
    const request = new TextEncoder().encode(args.map((a) => a.replace(/\s+/g, " ")).join("\n"));
    const ptr = wasm.rasura_alloc(request.length);
    new Uint8Array(wasm.memory.buffer, ptr, request.length).set(request);
    const packed = BigInt.asUintN(64, wasm.rasura_run(ptr, request.length, Math.floor(now / 864e5)));
    const [at, length] = [Number(packed >> 32n), Number(packed & 0xffffffffn)];
    const text = new TextDecoder().decode(new Uint8Array(wasm.memory.buffer, at, length));
    wasm.rasura_free(at, length);
    return JSON.parse(text);
  };
}

/** What was read at each position: a digit, or null when it was illegible or uncertain. */
export function readPositions(reading) {
  const parts = reading.match(/\[[^\]]*\]|[0-9A-Za-z?]/g) ?? [];
  return parts.map((p) => (p.length === 1 && p !== "?" ? p.toUpperCase() : null));
}

export function progress(kind, reading) {
  return { read: readPositions(reading).length, expected: LENGTH[kind] };
}

/** Splits a code the way it is printed on paper. */
export function groups(kind, code) {
  const sizes = {
    nfe: Array(11).fill(4),
    boleto: [5, 5, 5, 6, 5, 6, 1, 14],
    conta: [12, 12, 12, 12],
  }[kind];
  let at = 0;
  return sizes.map((size) => [at, code.slice(at, (at += size))]);
}
