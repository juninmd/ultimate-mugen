import fs from 'node:fs';
import * as THREE from 'three';
import { toon, withOutline } from './model/toon.mjs';
import { GlbWriter } from './glb.mjs';
import { Surface, rigid } from './surface.mjs';

const PALETTE = { stone: 0xd9c3ad, stoneDark: 0x8d6f72, gold: 0xe6b34a, line: 0x2a1e30 };
const PILLARS = 6;
const RADIUS = 13.4;
const STANDING = 1;
const FLAME = 1 + PILLARS;
const surface = new Surface();

function place(mesh, joint, parent = new THREE.Matrix4()) {
  mesh.updateMatrix();
  mesh.updateWorldMatrix(true, false);
  surface.add(mesh, parent.clone().multiply(mesh.matrix), rigid(joint));
}

function weathered() {
  const geometry = new THREE.CylinderGeometry(0.5, 0.72, 4.6, 7, 6);
  const position = geometry.attributes.position;
  for (let i = 0; i < position.count; i += 1) {
    const wobble = 1 + 0.07 * Math.sin(i * 12.9);
    position.setX(i, position.getX(i) * wobble);
    position.setZ(i, position.getZ(i) * wobble);
  }
  const flat = geometry.toNonIndexed();
  flat.computeVertexNormals();
  return flat;
}

function platform() {
  const r = RADIUS;
  const profile = [[r + 0.9, 0], [r + 0.9, -0.35], [r + 1.7, -0.36], [r + 1.7, -0.8], [r + 2.6, -0.82], [r + 2.6, -3]];
  const rim = new THREE.LatheGeometry(profile.map(([x, y]) => new THREE.Vector2(x, y)), 72).toNonIndexed();
  rim.computeVertexNormals();
  place(new THREE.Mesh(rim, toon(PALETTE.stone)), 0);
  const edge = new THREE.Mesh(new THREE.TorusGeometry(r + 0.55, 0.06, 5, 96).rotateX(Math.PI / 2), new THREE.MeshBasicMaterial({ color: 0x8ff7ea }));
  edge.position.y = 0.03;
  place(edge, 0);
}

function pillar(id) {
  const stone = toon(PALETTE.stone);
  const body = withOutline(new THREE.Mesh(weathered(), stone), PALETTE.line, 0.02);
  body.position.y = 2.3;
  const ring = new THREE.Mesh(new THREE.TorusGeometry(0.66, 0.07, 6, 20).rotateX(Math.PI / 2), toon(PALETTE.gold));
  ring.position.y = 0.9;
  const cap = withOutline(new THREE.Mesh(new THREE.CylinderGeometry(0.72, 0.56, 0.3, 7), stone), PALETTE.line, 0.02);
  cap.position.y = 4.62;
  [body, ring, cap].forEach((mesh) => place(mesh, STANDING + id));
  const flame = new THREE.Mesh(new THREE.OctahedronGeometry(0.24).scale(1, 1.6, 1), new THREE.MeshBasicMaterial({ color: 0x9ffcf0 }));
  place(flame, FLAME + id);
  const stump = withOutline(new THREE.Mesh(new THREE.CylinderGeometry(0.55, 0.8, 0.35, 7), toon(PALETTE.stoneDark)), PALETTE.line, 0.02);
  const angle = ((id + 0.5) / PILLARS) * Math.PI * 2;
  stump.position.set(Math.sin(angle) * 9.2, 0.17, Math.cos(angle) * 9.2);
  place(stump, 0);
}

function sentinels(count) {
  const shape = new THREE.Shape();
  shape.moveTo(-1.6, 0);
  shape.lineTo(-1.1, 13);
  shape.quadraticCurveTo(-0.4, 17.5, 4.6, 18.5);
  shape.quadraticCurveTo(1.7, 15.5, 1.4, 11);
  shape.lineTo(1.7, 0);
  const geometry = new THREE.ExtrudeGeometry(shape, { depth: 1.6, bevelEnabled: true, bevelSize: 0.25, bevelThickness: 0.25, bevelSegments: 1, curveSegments: 8 });
  geometry.translate(0, 0, -0.8);
  for (let i = 0; i < count; i += 1) {
    const angle = ((i + 0.5) / count) * Math.PI * 2;
    const mesh = withOutline(new THREE.Mesh(geometry, toon(0xc99b8e)), PALETTE.line, 0.05);
    mesh.scale.setScalar(0.72 + 0.22 * Math.abs(Math.sin(i * 2.4)));
    mesh.position.set(Math.sin(angle) * 28, -2.6, Math.cos(angle) * 28);
    mesh.rotation.y = angle + Math.PI / 2;
    place(mesh, 0);
  }
}

platform();
for (let id = 0; id < PILLARS; id += 1) pillar(id);
sentinels(9);
const glb = new GlbWriter();
const out = `${process.argv[2]}/arena.glb`;
glb.save(out, { scene: 0, scenes: [{ nodes: [0] }], nodes: [{ name: 'Arena', mesh: 0 }], meshes: [{ primitives: [surface.write(glb)] }] });
console.log('arena vertices', surface.positions.length / 3, 'triangles', surface.indices.length / 3, 'bytes', fs.statSync(out).size);
