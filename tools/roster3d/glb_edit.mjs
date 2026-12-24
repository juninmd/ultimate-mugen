import fs from 'node:fs';
import * as THREE from 'three';

const STORES = { 5120: Int8Array, 5121: Uint8Array, 5122: Int16Array, 5123: Uint16Array, 5125: Uint32Array, 5126: Float32Array };
const LANES = { SCALAR: 1, VEC2: 2, VEC3: 3, VEC4: 4, MAT4: 16 };

export class GlbEdit {
  constructor(path) {
    const file = fs.readFileSync(path);
    const jsonLength = file.readUInt32LE(12);
    this.doc = JSON.parse(file.subarray(20, 20 + jsonLength).toString());
    this.chunks = [Buffer.from(file.subarray(28 + jsonLength))];
    this.size = this.chunks[0].length;
    this.source = this.chunks[0];
  }

  read(index) {
    const accessor = this.doc.accessors[index];
    const view = this.doc.bufferViews[accessor.bufferView];
    const Store = STORES[accessor.componentType];
    const lanes = LANES[accessor.type];
    const stride = view.byteStride ?? lanes * Store.BYTES_PER_ELEMENT;
    const from = (view.byteOffset ?? 0) + (accessor.byteOffset ?? 0);
    const out = new Store(accessor.count * lanes);
    for (let i = 0; i < accessor.count; i += 1) {
      const row = this.source.subarray(from + i * stride, from + i * stride + lanes * Store.BYTES_PER_ELEMENT);
      out.set(new Store(new Uint8Array(row).buffer), i * lanes);
    }
    return out;
  }

  add(values, Store, type) {
    const code = Number(Object.keys(STORES).find((key) => STORES[key] === Store));
    const bytes = Buffer.from(new Store(values).buffer);
    const pad = (4 - (this.size % 4)) % 4;
    this.chunks.push(Buffer.alloc(pad), bytes);
    this.doc.bufferViews.push({ buffer: 0, byteOffset: this.size + pad, byteLength: bytes.length });
    this.size += pad + bytes.length;
    this.doc.accessors.push({ bufferView: this.doc.bufferViews.length - 1, componentType: code, count: values.length / LANES[type], type });
    return this.doc.accessors.length - 1;
  }

  material(color, glow = false) {
    const { r, g, b } = new THREE.Color().setHex(color, THREE.LinearSRGBColorSpace);
    const key = `${color}:${glow}`;
    this.doc.materials ??= [];
    const found = this.doc.materials.findIndex((m) => m.name === key);
    if (found >= 0) return found;
    this.doc.materials.push({ name: key, pbrMetallicRoughness: { baseColorFactor: [r, g, b, 1] }, ...(glow && { emissiveFactor: [r, g, b] }) });
    return this.doc.materials.length - 1;
  }

  node(name) {
    const at = this.doc.nodes.findIndex((n) => n.name === name);
    if (at < 0) throw new Error(`no node ${name}`);
    return at;
  }

  worlds() {
    const { nodes } = this.doc;
    const out = nodes.map(() => null);
    const parent = nodes.map(() => -1);
    nodes.forEach((n, i) => (n.children ?? []).forEach((c) => { parent[c] = i; }));
    const solve = (i) => {
      if (out[i]) return out[i];
      const n = nodes[i];
      const local = new THREE.Matrix4().compose(
        new THREE.Vector3(...(n.translation ?? [0, 0, 0])),
        new THREE.Quaternion(...(n.rotation ?? [0, 0, 0, 1])),
        new THREE.Vector3(...(n.scale ?? [1, 1, 1])),
      );
      out[i] = parent[i] < 0 ? local : solve(parent[i]).clone().multiply(local);
      return out[i];
    };
    nodes.forEach((_, i) => solve(i));
    return out;
  }

  child(parent, node) {
    this.doc.nodes.push(node);
    (this.doc.nodes[parent].children ??= []).push(this.doc.nodes.length - 1);
    return this.doc.nodes.length - 1;
  }

  save(path) {
    const bin = Buffer.concat([...this.chunks, Buffer.alloc((4 - (this.size % 4)) % 4)]);
    this.doc.buffers = [{ byteLength: bin.length }];
    let text = Buffer.from(JSON.stringify(this.doc));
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
