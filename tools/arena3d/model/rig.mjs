import * as THREE from 'three';
import { toon, withOutline } from './toon.mjs';
import { dress } from './outfit.mjs';
import { buildWeapon, BLADE } from './weapon.mjs';
import { Cloth } from './cloth.mjs';

const UP = new THREE.Vector3(0, 1, 0);
const twist = new THREE.Quaternion();
const parentTurn = new THREE.Quaternion();
const local = new THREE.Quaternion();
const world = (bone) => bone.getWorldPosition(new THREE.Vector3());

export class Rig {
  constructor(scene, source, look, clips) {
    this.look = look;
    this.group = new THREE.Group();
    this.model = source;
    this.group.add(source);
    scene.add(this.group);
    this.bones = {};
    this.materials = [];
    source.traverse((node) => {
      if (node.isBone) this.bones[node.name] = node;
    });
    const skins = [];
    source.traverse((node) => node.isSkinnedMesh && skins.push(node));
    for (const mesh of skins) {
      const joints = mesh.material.name === 'M_Joints';
      mesh.material = toon(joints ? look.joints : look.body, { rim: look.rim });
      mesh.frustumCulled = false;
      mesh.castShadow = true;
      this.materials.push(mesh.material);
      withOutline(mesh, look.outline, 0.007);
    }
    this.group.updateMatrixWorld(true);
    this.materials.push(...Object.values(dress(source, this.bones, look)).filter((m) => m.userData.uFlash));
    this.mixer = new THREE.AnimationMixer(source);
    this.clips = clips;
    this.actions = {};
    this.grip();
    this.cloths = this.hang(scene);
    this.lean = 0;
  }

  grip() {
    this.play('Sword_Idle', { fade: 0 });
    this.mixer.update(0);
    this.group.updateMatrixWorld(true);
    const { index_01_r: index, pinky_01_r: pinky, index_03_r: indexTip, pinky_03_r: pinkyTip, hand_r: hand, middle_01_r: middle } = this.bones;
    const axis = world(index).sub(world(pinky)).normalize();
    const center = world(index).add(world(pinky)).add(world(indexTip)).add(world(pinkyTip)).multiplyScalar(0.25);
    const edge = world(middle).sub(world(hand));
    edge.addScaledVector(axis, -edge.dot(axis)).normalize();
    const flat = new THREE.Vector3().crossVectors(edge, axis);
    this.weapon = buildWeapon(this.look);
    this.weapon.quaternion.setFromRotationMatrix(new THREE.Matrix4().makeBasis(edge, axis, flat));
    this.weapon.position.copy(center);
    this.group.add(this.weapon);
    this.weapon.updateWorldMatrix(true, false);
    hand.attach(this.weapon);
    this.weapon.traverse((node) => node.isMesh && !node.material.isMeshBasicMaterial && (node.castShadow = true));
  }

  hang(scene) {
    this.group.updateMatrixWorld(true);
    const inverse = this.bones.pelvis.matrixWorld.clone().invert();
    const hips = world(this.bones.pelvis);
    return [[-0.15, -0.09, -0.95], [0, -0.17, 0], [0.15, -0.09, 0.95]].map(([x, z, turn]) => {
      const at = hips.clone().add(new THREE.Vector3(x * 0.85, 0.1, z + 0.03));
      const tangent = new THREE.Vector3(Math.cos(turn), 0, Math.sin(turn)).transformDirection(inverse);
      return new Cloth(scene, this.bones.pelvis, this.look, {
        offset: at.applyMatrix4(inverse), tangent, width: 0.16, length: x ? 0.62 : 0.78,
      });
    });
  }

  play(name, { fade = 0.12, speed = 1, loop = true, from = 0, restart = true } = {}) {
    if (this.current === name && !restart) {
      this.actions[name].timeScale = speed;
      return;
    }
    const clip = this.clips[name];
    const action = this.actions[name] ?? (this.actions[name] = this.mixer.clipAction(clip));
    const before = this.actions[this.current];
    action.reset();
    action.setLoop(loop ? THREE.LoopRepeat : THREE.LoopOnce, Infinity);
    action.clampWhenFinished = !loop;
    action.timeScale = speed;
    action.time = from;
    action.setEffectiveWeight(1);
    action.play();
    if (before && before !== action) {
      if (fade > 0) before.crossFadeTo(action, fade, false);
      else before.stop();
    }
    this.current = name;
  }

  pose(dt, { x, y, z, yaw, legs = 0, pitch = 0 }) {
    this.group.position.set(x, y, z);
    this.lean += (legs - this.lean) * Math.min(1, dt * 14);
    this.group.rotation.set(pitch, yaw + this.lean, 0, 'YXZ');
    this.mixer.update(dt);
    this.group.updateMatrixWorld(true);
    if (Math.abs(this.lean) > 0.01) {
      this.turnBone(this.bones.spine_01, -this.lean * 0.5);
      this.turnBone(this.bones.spine_03, -this.lean * 0.5);
    }
  }

  turnBone(bone, angle) {
    twist.setFromAxisAngle(UP, angle);
    bone.parent.getWorldQuaternion(parentTurn);
    local.copy(parentTurn).invert().multiply(twist).multiply(parentTurn);
    bone.quaternion.premultiply(local);
    bone.updateMatrixWorld(true);
  }

  swing(dt, floor) {
    for (const cloth of this.cloths) cloth.update(dt, floor);
  }

  blade(base, tip) {
    base.set(0, BLADE.base, 0).applyMatrix4(this.weapon.matrixWorld);
    tip.set(0, BLADE.tip, 0).applyMatrix4(this.weapon.matrixWorld);
  }

  flash(amount) {
    for (const material of this.materials) material.userData.uFlash.value = amount;
  }

  show(visible) {
    this.group.visible = visible;
    for (const cloth of this.cloths) cloth.mesh.visible = visible;
  }
}
