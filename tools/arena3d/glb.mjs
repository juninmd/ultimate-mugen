import fs from 'node:fs';

const TYPES = { f32: [5126, Float32Array], i16: [5122, Int16Array], i8: [5120, Int8Array], u8: [5121, Uint8Array], u16: [5123, Uint16Array], u32: [5125, Uint32Array] };
const LANES = { SCALAR: 1, VEC3: 3, VEC4: 4, MAT4: 16 };

export class GlbWriter {
  constructor() {
    this.views = [];
    this.accessors = [];
    this.chunks = [];
    this.size = 0;
    this.known = new Map();
  }

  add(values, kind, type, { normalized = false, stride = 0, bounds = false } = {}) {
    const [code, Store] = TYPES[kind];
    const lanes = LANES[type];
    const count = values.length / lanes;
    const wide = stride ? stride / Store.BYTES_PER_ELEMENT : lanes;
    const packed = new Store(count * wide);
    for (let i = 0; i < count; i += 1) for (let k = 0; k < lanes; k += 1) packed[i * wide + k] = values[i * lanes + k];
    const bytes = Buffer.from(packed.buffer);
    const key = `${kind}${type}${bytes.toString('base64')}`;
    if (this.known.has(key)) return this.known.get(key);
    const pad = (4 - (this.size % 4)) % 4;
    if (pad) this.chunks.push(Buffer.alloc(pad));
    this.size += pad;
    this.views.push({ buffer: 0, byteOffset: this.size, byteLength: bytes.length, ...(stride && { byteStride: stride }) });
    this.chunks.push(bytes);
    this.size += bytes.length;
    const accessor = { bufferView: this.views.length - 1, componentType: code, count, type, ...(normalized && { normalized }) };
    if (bounds) {
      const pick = (f, start) => Array.from({ length: lanes }, (_, k) => {
        let best = start;
        for (let i = 0; i < count; i += 1) best = f(best, packed[i * wide + k]);
        return best;
      });
      Object.assign(accessor, { min: pick(Math.min, Infinity), max: pick(Math.max, -Infinity) });
    }
    this.accessors.push(accessor);
    this.known.set(key, this.accessors.length - 1);
    return this.accessors.length - 1;
  }

  save(path, doc) {
    const pad = (4 - (this.size % 4)) % 4;
    const bin = Buffer.concat([...this.chunks, Buffer.alloc(pad)]);
    const json = { asset: { version: '2.0', generator: 'tools/arena3d' }, extensionsUsed: ['KHR_mesh_quantization'], extensionsRequired: ['KHR_mesh_quantization'], ...doc, bufferViews: this.views, accessors: this.accessors, buffers: [{ byteLength: bin.length }] };
    let text = Buffer.from(JSON.stringify(json));
    text = Buffer.concat([text, Buffer.alloc((4 - (text.length % 4)) % 4, 0x20)]);
    const head = Buffer.alloc(20);
    head.write('glTF');
    [2, 28 + text.length + bin.length, text.length, 0x4e4f534a].forEach((v, i) => head.writeUInt32LE(v, 4 + i * 4));
    const mid = Buffer.alloc(8);
    mid.writeUInt32LE(bin.length);
    mid.writeUInt32LE(0x004e4942, 4);
    fs.writeFileSync(path, Buffer.concat([head, text, mid, bin]));
  }
}
