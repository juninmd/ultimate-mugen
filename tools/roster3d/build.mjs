import * as THREE from 'three';
import { GlbEdit } from './glb_edit.mjs';
import { paintBody } from './body.mjs';
import { LOOKS } from './looks.mjs';
import { addMantle } from './mantle.mjs';
import { bladeParts, gearParts, maskParts } from './parts.mjs';
import { wingParts } from './wings.mjs';

const KEEP = 0.34;
const JOINTS = ['pelvis', 'spine_03', 'Head', ...['l', 'r'].flatMap((s) => [`lowerarm_${s}`, `hand_${s}`, `calf_${s}`, `thigh_${s}`])];
const [, , source, target] = process.argv;

function heldBlade(glb, worlds) {
  const hand = worlds[glb.node('hand_r')];
  const local = (name) => new THREE.Vector3().setFromMatrixPosition(hand.clone().invert().multiply(worlds[glb.node(name)]));
  const axis = local('index_01_r').sub(local('pinky_01_r')).normalize();
  const reach = local('middle_01_r');
  const edge = reach.clone().addScaledVector(axis, -reach.dot(axis)).normalize();
  const flat = new THREE.Vector3().crossVectors(edge, axis);
  return new THREE.Matrix4().makeBasis(edge, axis, flat).setPosition(0.03, 0.095, 0);
}

function attach(glb, joint, name, parts, toLocal) {
  const groups = new Map();
  for (const { geometry, color, glow } of parts) {
    const flat = (geometry.index ? geometry.toNonIndexed() : geometry).applyMatrix4(toLocal);
    const material = glb.material(color, glow);
    if (!groups.has(material)) groups.set(material, []);
    groups.get(material).push(...flat.attributes.position.array);
  }
  const primitives = [...groups].map(([material, values]) => weld(glb, values, material));
  glb.doc.meshes.push({ name, primitives });
  glb.child(joint, { name, mesh: glb.doc.meshes.length - 1 });
}

function weld(glb, values, material) {
  const known = new Map();
  const points = [];
  const index = [];
  for (let i = 0; i < values.length; i += 3) {
    const row = values.slice(i, i + 3);
    const key = row.map((v) => v.toFixed(4)).join();
    if (!known.has(key)) known.set(key, points.push(row) - 1);
    index.push(known.get(key));
  }
  return { attributes: { POSITION: glb.add(points.flat(), Float32Array, 'VEC3') }, indices: glb.add(index, Uint16Array, 'SCALAR'), material };
}

async function build(look, out) {
  const glb = new GlbEdit(source);
  const worlds = glb.worlds();
  const spots = Object.fromEntries(JOINTS.map((name) => [name, new THREE.Vector3().setFromMatrixPosition(worlds[glb.node(name)])]));
  await paintBody(glb, look.body, KEEP);
  const chains = addMantle(glb, worlds, look);
  const parts = [...maskParts(look, spots.Head.y + 0.085, spots.Head.z + 0.01), ...gearParts(look, spots), ...(look.wings ? wingParts(look, 1.36, -0.13) : [])];
  for (const joint of new Set(parts.map((p) => p.joint))) {
    const node = glb.node(joint);
    attach(glb, node, `Gear_${joint}`, parts.filter((p) => p.joint === joint), worlds[node].clone().invert());
  }
  attach(glb, glb.node('hand_r'), 'Blade', bladeParts(look), heldBlade(glb, worlds));
  glb.save(out);
  const triangles = glb.doc.meshes.flatMap((m) => m.primitives).reduce((n, p) => n + glb.doc.accessors[p.indices].count / 3, 0);
  console.log(out, triangles, 'triangles', JSON.stringify(chains));
}

await build(LOOKS.base, `${target}/model.glb`);
await build(LOOKS.fullMoon, `${target}/model_awakened.glb`);
