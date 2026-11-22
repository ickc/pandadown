// pandadown for JavaScript: the pandadown command, built for wasm32-wasip1, run
// with a minimal WASI of its own (standard input and output in memory, no
// files), so it works the same in Node, Deno, Bun and browsers, with no
// dependencies.
//
//   import { load } from "./pandadown.mjs";
//   const pandadown = await load(wasmBytes);          // or a WebAssembly.Module
//   pandadown.convert("Hello *world*");                // HTML
//   pandadown.convert(text, { from: "gfm", to: "json" });
//   pandadown.convert(text, { from: "commonmark_x", to: "commonmark_x" });

class Exit extends Error {
  constructor(code) {
    super(`exit ${code}`);
    this.code = code;
  }
}

const EBADF = 8;
const ENOTCAPABLE = 76;

export async function load(source) {
  const module =
    source instanceof WebAssembly.Module ? source : await WebAssembly.compile(source);
  return {
    /** Convert `input`; throws an Error (with the messages) on failure. */
    convert(input, { from = "commonmark", to = "html", args = [] } = {}) {
      return run(module, ["pandadown", "-f", from, "-t", to, ...args], input);
    },
  };
}

function run(module, argv, input) {
  const stdin = new TextEncoder().encode(input);
  let stdinPos = 0;
  const out = [];
  const err = [];
  let memory;
  const view = () => new DataView(memory.buffer);
  const bytes = () => new Uint8Array(memory.buffer);
  const args = argv.map((a) => new TextEncoder().encode(a + "\0"));
  const wasi = {
    args_sizes_get(argc, size) {
      view().setUint32(argc, args.length, true);
      view().setUint32(size, args.reduce((n, a) => n + a.length, 0), true);
      return 0;
    },
    args_get(argv_, buf) {
      let p = buf;
      args.forEach((a, i) => {
        view().setUint32(argv_ + 4 * i, p, true);
        bytes().set(a, p);
        p += a.length;
      });
      return 0;
    },
    environ_sizes_get(count, size) {
      view().setUint32(count, 0, true);
      view().setUint32(size, 0, true);
      return 0;
    },
    environ_get() {
      return 0;
    },
    random_get(buf, len) {
      crypto.getRandomValues(bytes().subarray(buf, buf + len));
      return 0;
    },
    // imported by Rust 1.100's std; nanoseconds: the wall clock for clock
    // 0 (realtime), else the monotonic one
    clock_time_get(id, _precision, time) {
      const ms = id === 0 ? Date.now() : performance.now();
      view().setBigUint64(time, BigInt(Math.round(ms * 1e6)), true);
      return 0;
    },
    fd_fdstat_get(fd, stat) {
      if (fd > 2) return EBADF;
      const v = view();
      v.setUint8(stat, 2); // a character device
      v.setUint16(stat + 2, 0, true);
      v.setBigUint64(stat + 8, 0xffffffffn, true);
      v.setBigUint64(stat + 16, 0xffffffffn, true);
      return 0;
    },
    fd_filestat_get() {
      return EBADF;
    },
    fd_prestat_get() {
      return EBADF;
    },
    fd_prestat_dir_name() {
      return EBADF;
    },
    fd_close() {
      return 0;
    },
    path_open() {
      return ENOTCAPABLE;
    },
    fd_read(fd, iovs, n, nread) {
      if (fd !== 0) return EBADF;
      let total = 0;
      for (let i = 0; i < n; i++) {
        const ptr = view().getUint32(iovs + 8 * i, true);
        const len = view().getUint32(iovs + 8 * i + 4, true);
        const chunk = stdin.subarray(stdinPos, stdinPos + len);
        bytes().set(chunk, ptr);
        stdinPos += chunk.length;
        total += chunk.length;
        if (chunk.length < len) break;
      }
      view().setUint32(nread, total, true);
      return 0;
    },
    fd_write(fd, iovs, n, nwritten) {
      if (fd !== 1 && fd !== 2) return EBADF;
      let total = 0;
      for (let i = 0; i < n; i++) {
        const ptr = view().getUint32(iovs + 8 * i, true);
        const len = view().getUint32(iovs + 8 * i + 4, true);
        (fd === 1 ? out : err).push(bytes().slice(ptr, ptr + len));
        total += len;
      }
      view().setUint32(nwritten, total, true);
      return 0;
    },
    proc_exit(code) {
      throw new Exit(code);
    },
  };
  const instance = new WebAssembly.Instance(module, { wasi_snapshot_preview1: wasi });
  memory = instance.exports.memory;
  let code = 0;
  try {
    instance.exports._start();
  } catch (e) {
    if (!(e instanceof Exit)) throw e;
    code = e.code;
  }
  const text = (chunks) => {
    const all = new Uint8Array(chunks.reduce((n, c) => n + c.length, 0));
    let p = 0;
    for (const c of chunks) {
      all.set(c, p);
      p += c.length;
    }
    return new TextDecoder().decode(all);
  };
  if (code !== 0) throw new Error(text(err) || `pandadown exited with ${code}`);
  return text(out);
}
