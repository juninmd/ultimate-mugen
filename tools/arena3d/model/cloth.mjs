import * as THREE from 'three';
import { toon } from './toon.mjs';

const SEGMENTS = 7;
const GRAVITY = -14;
const scratch = new THREE.Vector3();
const side = new THREE.Vector3();
const core = new THREE.Vector3();

export class Cloth {
  constructor(scene, bone, look, { offset, tangent, width, length, flare = 1.35 }) {
    this.bone = bone;
    this.offset = offset;
    this.tangent = tangent;
    this.width = width;
    this.flare = flare;
    this.step = length / SEGMENTS;
    this.points = Array.from({ length: SEGMENTS + 1 }, () => new THREE.Vector3());
    this.previous = this.points.map((p) => p.clone());
    this.geometry = new THREE.BufferGeometry();
    this.positions = new Float32Array((SEGMENTS + 1) * 4 * 3);
    this.geometry.setAttribute('position', new THREE.BufferAttribute(this.positions, 3).setUsage(THREE.DynamicDrawUsage));
    const index = [];
    for (let i = 0; i < SEGMENTS; i += 1) {
      for (let k = 0; k < 3; k += 1) {
        const a = i * 4 + k;
        index.push(a, a + 4, a + 1, a + 1, a + 4, a + 5);
      }
    }
    const trimmed = [];
    const plain = [];
    for (let i = 0; i < index.length; i += 6) {
      const column = (i / 6) % 3;
      const row = Math.floor(i / 18);
      (column !== 1 || row === SEGMENTS - 1 ? trimmed : plain).push(...index.slice(i, i + 6));
    }
    this.geometry.setIndex([...plain, ...trimmed]);
    this.geometry.addGroup(0, plain.length, 0);
    this.geometry.addGroup(plain.length, trimmed.length, 1);
    this.mesh = new THREE.Mesh(this.geometry, [
      toon(look.cloth, { side: THREE.DoubleSide, rim: look.rim, rimPower: 0.2 }),
      toon(look.clothEdge, { side: THREE.DoubleSide }),
    ]);
    this.mesh.frustumCulled = false;
    this.mesh.castShadow = true;
    scene.add(this.mesh);
    this.fresh = true;
  }

  anchor(target) {
    return target.copy(this.offset).applyMatrix4(this.bone.matrixWorld);
  }

  update(dt, floor) {
    if (dt <= 0) return;
    const { points, previous } = this;
    this.anchor(points[0]);
    core.setFromMatrixPosition(this.bone.matrixWorld);
    if (this.fresh || points[0].distanceTo(points[1]) > 1.2) {
      points.forEach((p, i) => {
        p.copy(points[0]);
        p.y -= i * this.step;
        previous[i].copy(p);
      });
      this.fresh = false;
    }
    const drag = Math.pow(0.9, dt * 60);
    for (let i = 1; i <= SEGMENTS; i += 1) {
      const p = points[i];
      const q = previous[i];
      scratch.copy(p).sub(q).multiplyScalar(drag).clampLength(0, 0.25);
      q.copy(p);
      p.add(scratch);
      p.y += GRAVITY * dt * dt;
    }
    for (let pass = 0; pass < 3; pass += 1) {
      for (let i = 1; i <= SEGMENTS; i += 1) {
        const p = points[i];
        const x = p.x - core.x;
        const z = p.z - core.z;
        const away = Math.hypot(x, z);
        const keep = 0.16 + i * 0.022;
        if (away < keep && away > 1e-4) {
          p.x = core.x + (x / away) * keep;
          p.z = core.z + (z / away) * keep;
        }
        p.y = Math.max(p.y, floor + 0.04);
        scratch.copy(p).sub(points[i - 1]);
        const length = scratch.length() || 1;
        p.copy(points[i - 1]).addScaledVector(scratch, this.step / length);
      }
    }
    this.write();
  }

  write() {
    side.copy(this.tangent).transformDirection(this.bone.matrixWorld);
    let at = 0;
    for (let i = 0; i <= SEGMENTS; i += 1) {
      const p = this.points[i];
      const half = this.width * (1 + (this.flare - 1) * (i / SEGMENTS)) * 0.5;
      for (const k of [-1, -0.82, 0.82, 1]) {
        this.positions[at] = p.x + side.x * half * k;
        this.positions[at + 1] = p.y + side.y * half * k;
        this.positions[at + 2] = p.z + side.z * half * k;
        at += 3;
      }
    }
    this.geometry.attributes.position.needsUpdate = true;
    this.geometry.computeVertexNormals();
  }
}
