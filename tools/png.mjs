// Writes PNG files: png(file, w, h, bytes, channels)
import zlib from 'node:zlib'; import fs from 'node:fs';
const T = new Uint32Array(256).map((_, n) => { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; return c >>> 0; });
const crc = b => { let c = 0xffffffff; for (const x of b) c = T[(c ^ x) & 255] ^ (c >>> 8); return (c ^ 0xffffffff) >>> 0; };
const chunk = (t, d) => { const b = Buffer.alloc(12 + d.length); b.writeUInt32BE(d.length); b.write(t, 4, 'latin1'); d.copy(b, 8); b.writeUInt32BE(crc(b.subarray(4, 8 + d.length)), 8 + d.length); return b; };
export function png(file, w, h, px, n = 3) {
  const s = w * n, raw = Buffer.alloc((s + 1) * h);
  // Paeth for every line: heights change little from point to point.
  for (let y = 0; y < h; y++) { const o = y * (s + 1); raw[o] = 4; for (let i = 0; i < s; i++) { const a = i >= n ? px[y * s + i - n] : 0, b = y ? px[(y - 1) * s + i] : 0, c = y && i >= n ? px[(y - 1) * s + i - n] : 0, p = a + b - c, pa = Math.abs(p - a), pb = Math.abs(p - b), pc = Math.abs(p - c); raw[o + 1 + i] = px[y * s + i] - (pa <= pb && pa <= pc ? a : pb <= pc ? b : c); } }
  const head = Buffer.alloc(13); head.writeUInt32BE(w); head.writeUInt32BE(h, 4); head[8] = 8; head[9] = n === 3 ? 2 : n === 4 ? 6 : 0;
  fs.writeFileSync(file, Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', head), chunk('IDAT', zlib.deflateSync(raw, { level: 9 })), chunk('IEND', Buffer.alloc(0))])); return fs.statSync(file).size;
}
