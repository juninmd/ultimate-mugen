import * as THREE from 'three';

const UNLIT = 255;
const WIDEST = 0.06;
const hex = new THREE.Color();

function outlineCode(mesh) {
  const shell = mesh.children.find((child) => child.isMesh && child.material.side === THREE.BackSide);
  if (!shell) return 0;
  const width = Number(shell.material.customProgramCacheKey().slice(7)) * mesh.getWorldScale(new THREE.Vector3()).x;
  return Math.round((width / WIDEST) * 254);
}

export class Surface {
  constructor() {
    this.known = new Map();
    this.positions = [];
    this.normals = [];
    this.colors = [];
    this.joints = [];
    this.weights = [];
    this.indices = [];
  }

  vertex(position, normal, color, joints, weights) {
    const n = normal.map((v) => Math.round(Math.max(-1, Math.min(1, v)) * 127));
    const key = [position.map((v) => v.toFixed(5)), n, color, joints, weights].join();
    if (!this.known.has(key)) {
      this.known.set(key, this.positions.length / 3);
      this.positions.push(...position);
      this.normals.push(...n);
      this.colors.push(...color);
      this.joints.push(...joints);
      this.weights.push(...weights);
    }
    return this.known.get(key);
  }

  add(mesh, transform, bind) {
    const { geometry } = mesh;
    const normalMatrix = new THREE.Matrix3().getNormalMatrix(transform);
    const flipped = transform.determinant() < 0;
    const position = geometry.attributes.position;
    const normal = geometry.attributes.normal;
    const count = geometry.index ? geometry.index.count : position.count;
    const at = new THREE.Vector3();
    const up = new THREE.Vector3();
    const unlit = mesh.material.isMeshBasicMaterial;
    const code = unlit ? UNLIT : outlineCode(mesh);
    const [r, g, b] = [16, 8, 0].map((shift) => (hex.copy(mesh.material.color).getHex() >> shift) & 255);
    for (let i = 0; i + 2 < count; i += 3) {
      const corners = (flipped ? [0, 2, 1] : [0, 1, 2]).map((k) => {
        const v = geometry.index ? geometry.index.getX(i + k) : i + k;
        at.fromBufferAttribute(position, v).applyMatrix4(transform);
        up.fromBufferAttribute(normal, v).applyMatrix3(normalMatrix).normalize();
        const { joints, weights } = bind(v);
        return this.vertex(at.toArray(), up.toArray(), [r, g, b, code], joints, weights);
      });
      if (new Set(corners).size === 3) this.indices.push(...corners);
    }
  }

  write(glb) {
    const count = this.positions.length / 3;
    return {
      attributes: {
        POSITION: glb.add(this.positions, 'f32', 'VEC3', { bounds: true }),
        NORMAL: glb.add(this.normals, 'i8', 'VEC3', { normalized: true, stride: 4 }),
        COLOR_0: glb.add(this.colors, 'u8', 'VEC4', { normalized: true }),
        JOINTS_0: glb.add(this.joints, 'u8', 'VEC4'),
        WEIGHTS_0: glb.add(this.weights, 'u8', 'VEC4', { normalized: true }),
      },
      indices: glb.add(this.indices, count > 65535 ? 'u32' : 'u16', 'SCALAR'),
    };
  }
}

export const rigid = (joint) => () => ({ joints: [joint, 0, 0, 0], weights: [255, 0, 0, 0] });

export function blended(mesh, names, order) {
  const { skinIndex, skinWeight } = mesh.geometry.attributes;
  return (v) => {
    const raw = [0, 1, 2, 3].map((k) => skinWeight.getComponent(v, k));
    const total = raw.reduce((a, b) => a + b, 0) || 1;
    const weights = raw.map((w) => Math.round((w / total) * 255));
    weights[weights.indexOf(Math.max(...weights))] += 255 - weights.reduce((a, b) => a + b, 0);
    return { joints: [0, 1, 2, 3].map((k) => (weights[k] ? order.get(names[skinIndex.getComponent(v, k)]) : 0)), weights };
  };
}
