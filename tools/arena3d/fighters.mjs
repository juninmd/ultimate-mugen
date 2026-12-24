import fs from 'node:fs';
import * as THREE from 'three';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';
import { Rig } from './model/rig.mjs';
import { LOOKS } from './model/looks.mjs';
import { BLADE } from './model/weapon.mjs';
import { GlbWriter } from './glb.mjs';
import { Surface, blended, rigid } from './surface.mjs';

globalThis.self = globalThis;
const [, , source, target] = process.argv;
const load = async (file) => {
  const bytes = fs.readFileSync(`${source}/${file}`);
  return new GLTFLoader().parseAsync(bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.length), '');
};

function bake(look, source, clips, out) {
  const rest = new Map();
  source.traverse((node) => rest.set(node, { p: node.position.clone(), q: node.quaternion.clone(), s: node.scale.clone() }));
  const scene = new THREE.Scene();
  const rig = new Rig(scene, source, look, Object.fromEntries(clips.map((c) => [c.name, c])));
  const skins = [];
  source.traverse((node) => node.isSkinnedMesh && node.material.side !== THREE.BackSide && skins.push(node));
  const { bones, boneInverses } = skins[0].skeleton;
  const names = bones.map((bone) => bone.name);
  const order = new Map(names.map((name, i) => [name, i]));
  const surface = new Surface();
  for (const mesh of skins) {
    mesh.skeleton.bones.forEach((bone, i) => {
      if (bone.name !== names[i] || !mesh.skeleton.boneInverses[i].equals(boneInverses[i])) throw new Error('skeletons differ');
    });
    surface.add(mesh, mesh.bindMatrix, blended(mesh, names, order));
  }
  for (const [i, bone] of bones.entries()) {
    const walk = (node, matrix) => {
      for (const child of node.children) {
        if (child.isBone) continue;
        const local = matrix.clone().multiply(new THREE.Matrix4().compose(child.position, child.quaternion, child.scale));
        if (child.isMesh && child.material.side !== THREE.BackSide) surface.add(child, local, rigid(i));
        walk(child, local);
      }
    };
    walk(bone, boneInverses[i].clone().invert());
  }
  const glb = new GlbWriter();
  const primitive = surface.write(glb);
  const nodes = [];
  const index = new Map();
  const visit = (node, parent) => {
    if (!node.isBone && node !== source && !node.children.some((c) => c.isBone)) return;
    if (node.isMesh) return;
    const { p, q, s } = rest.get(node);
    const at = nodes.length;
    index.set(node.name, at);
    nodes.push({ name: node.name || 'scene', translation: p.toArray(), rotation: q.toArray(), scale: s.toArray(), children: [] });
    if (parent !== null) nodes[parent].children.push(at);
    node.children.forEach((child) => visit(child, at));
  };
  visit(source, null);
  nodes.forEach((node) => node.children.length || delete node.children);
  const body = nodes.length;
  nodes.push({ name: 'Body', mesh: 0, skin: 0 });
  const hand = order.get('hand_r');
  const weapon = boneInverses[hand].clone().invert().multiply(rig.weapon.matrix.compose(rig.weapon.position, rig.weapon.quaternion, rig.weapon.scale));
  const onBlade = (y) => new THREE.Vector3(0, y, 0).applyMatrix4(weapon).toArray();
  const pelvis = order.get('pelvis');
  const settled = boneInverses[pelvis].clone().invert();
  const extras = {
    hand, pelvis, spine: [order.get('spine_01'), order.get('spine_03')],
    blade: [onBlade(BLADE.base), onBlade(BLADE.tip)],
    cloths: rig.cloths.map((cloth) => ({
      offset: cloth.offset.clone().applyMatrix4(settled).toArray(),
      tangent: cloth.tangent.clone().transformDirection(settled).toArray(),
      width: cloth.width, length: cloth.step * 7,
    })),
  };
  glb.save(out, {
    scene: 0, scenes: [{ nodes: [0, body] }], nodes, extras,
    meshes: [{ primitives: [primitive] }],
    skins: [{ joints: names.map((name) => index.get(name)), inverseBindMatrices: glb.add(boneInverses.flatMap((m) => m.elements), 'f32', 'MAT4') }],
  });
  console.log(look.id, 'vertices', surface.positions.length / 3, 'triangles', surface.indices.length / 3, 'bytes', fs.statSync(out).size, JSON.stringify(extras));
}

const [a, b] = [await load('fighter-a.glb'), await load('fighter-b.glb')];
bake(LOOKS.alvor, a.scene, a.animations, `${target}/alvor.glb`);
bake(LOOKS.vespera, b.scene, a.animations, `${target}/vespera.glb`);
