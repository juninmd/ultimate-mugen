import * as THREE from 'three';
import { toon, withOutline } from './toon.mjs';

const point = (bone) => bone.getWorldPosition(new THREE.Vector3());

function shell(radius, height, taper, arc = Math.PI * 2) {
  const geometry = new THREE.CylinderGeometry(radius, radius * taper, height, 14, 3, true, -arc / 2, arc);
  const position = geometry.attributes.position;
  for (let i = 0; i < position.count; i += 1) {
    const flare = 1 + 0.12 * Math.abs(position.getY(i) / height);
    position.setX(i, position.getX(i) * flare);
    position.setZ(i, position.getZ(i) * flare);
  }
  geometry.computeVertexNormals();
  return geometry;
}

function plate(points, depth, bevel = 0.008) {
  const shape = new THREE.Shape(points.map(([x, y]) => new THREE.Vector2(x, y)));
  const geometry = new THREE.ExtrudeGeometry(shape, {
    depth, bevelEnabled: true, bevelSize: bevel, bevelThickness: bevel, bevelSegments: 2, curveSegments: 6,
  });
  geometry.translate(0, 0, -depth / 2);
  return geometry;
}

function wrap(geometry, amount) {
  const position = geometry.attributes.position;
  for (let i = 0; i < position.count; i += 1) position.setZ(i, position.getZ(i) - amount * position.getX(i) ** 2);
  geometry.computeVertexNormals();
  return geometry;
}

const CRESTS = {
  fin: (material) => {
    const shape = new THREE.Shape();
    shape.moveTo(0.1, -0.02);
    shape.quadraticCurveTo(0.12, 0.16, -0.02, 0.26);
    shape.quadraticCurveTo(-0.2, 0.32, -0.36, 0.2);
    shape.quadraticCurveTo(-0.2, 0.2, -0.13, 0.08);
    shape.quadraticCurveTo(-0.1, 0, -0.12, -0.08);
    const geometry = new THREE.ExtrudeGeometry(shape, { depth: 0.018, bevelEnabled: true, bevelSize: 0.008, bevelThickness: 0.006, bevelSegments: 1 });
    geometry.translate(0, 0, -0.009);
    geometry.rotateY(-Math.PI / 2);
    const mesh = new THREE.Mesh(geometry, material);
    mesh.scale.setScalar(0.66);
    mesh.rotation.x = -0.35;
    mesh.position.set(0, 0.16, -0.02);
    return [mesh];
  },
  blades: (material) => [-1, 1].map((side) => {
    const mesh = new THREE.Mesh(plate([[0, -0.05], [0.05, 0.02], [0.03, 0.2], [-0.06, 0.38], [-0.03, 0.12]], 0.012), material);
    mesh.position.set(side * 0.1, 0.15, -0.03);
    mesh.rotation.set(-0.95, side * Math.PI / 2, 0, 'YXZ');
    mesh.rotateZ(0.3);
    return mesh;
  }),
};

export function dress(model, bones, look) {
  const mats = {
    armor: toon(look.armor, { rim: look.rim, side: THREE.DoubleSide }),
    trim: toon(look.trim, { rim: 0xffffff }),
    glow: new THREE.MeshBasicMaterial({ color: look.glow }),
  };
  const put = (boneName, mesh, position, quaternion, outlined = true) => {
    mesh.position.copy(position);
    if (quaternion) mesh.quaternion.copy(quaternion);
    if (outlined) withOutline(mesh, look.outline, 0.007);
    mesh.castShadow = true;
    model.parent.add(mesh);
    mesh.updateWorldMatrix(true, false);
    bones[boneName].attach(mesh);
    return mesh;
  };
  const along = (from, to, t) => {
    const a = point(bones[from]);
    const b = point(bones[to]);
    const direction = b.clone().sub(a).normalize();
    return { at: a.lerp(b, t), direction, turn: new THREE.Quaternion().setFromUnitVectors(new THREE.Vector3(0, -1, 0), direction) };
  };

  for (const side of ['l', 'r']) {
    const sign = side === 'l' ? 1 : -1;
    const arm = along(`lowerarm_${side}`, `hand_${side}`, 0.52);
    put(`lowerarm_${side}`, new THREE.Mesh(shell(0.062, 0.19, 0.82), mats.armor), arm.at, arm.turn);
    const cuff = along(`lowerarm_${side}`, `hand_${side}`, 0.16);
    put(`lowerarm_${side}`, new THREE.Mesh(new THREE.TorusGeometry(0.066, 0.011, 6, 16).rotateX(Math.PI / 2), mats.trim), cuff.at, cuff.turn, false);
    const shin = along(`calf_${side}`, `foot_${side}`, 0.45);
    put(`calf_${side}`, new THREE.Mesh(shell(0.088, 0.3, 0.72), mats.armor), shin.at, shin.turn);
    const knee = point(bones[`calf_${side}`]).add(new THREE.Vector3(0, 0.01, 0.065));
    put(`calf_${side}`, new THREE.Mesh(new THREE.SphereGeometry(0.052, 10, 8).scale(1, 1.25, 0.6), mats.trim), knee);
    const shoulder = along(`upperarm_${side}`, `lowerarm_${side}`, 0.1);
    for (let layer = 0; layer < 3; layer += 1) {
      const cap = new THREE.SphereGeometry(0.122 - layer * 0.014, 14, 6, 0, Math.PI * 2, 0, Math.PI * 0.42);
      cap.scale(1, 0.8, 1.05);
      const mesh = new THREE.Mesh(cap, layer === 1 ? mats.trim : mats.armor);
      const spot = shoulder.at.clone().addScaledVector(shoulder.direction, 0.045 * layer - 0.035);
      const tilt = new THREE.Quaternion().setFromEuler(new THREE.Euler(0, 0, -sign * (0.55 + layer * 0.22)));
      put(`upperarm_${side}`, mesh, spot, tilt);
    }
  }

  const chest = point(bones.spine_03);
  const neck = point(bones.neck_01);
  const chestY = chest.y + (neck.y - chest.y) * 0.45;
  const breast = wrap(plate([[-0.14, 0.06], [-0.07, 0.085], [0, 0.1], [0.07, 0.085], [0.14, 0.06], [0.1, -0.05], [0.05, -0.09], [0, -0.12], [-0.05, -0.09], [-0.1, -0.05]], 0.024, 0.012), 3.2);
  put('spine_03', new THREE.Mesh(breast, mats.armor), new THREE.Vector3(0, chestY, chest.z + look.chestDepth));
  put('spine_03', new THREE.Mesh(new THREE.OctahedronGeometry(0.036).scale(1, 1.4, 0.5), mats.glow), new THREE.Vector3(0, chestY + 0.01, chest.z + look.chestDepth + 0.03), null, false);
  const collar = new THREE.TorusGeometry(0.088, 0.02, 8, 20, Math.PI * 1.5).rotateZ(Math.PI * 0.75 + Math.PI).rotateX(Math.PI / 2 - 0.25);
  put('spine_03', new THREE.Mesh(collar, mats.trim), new THREE.Vector3(0, neck.y - 0.005, neck.z + 0.005));

  const hips = point(bones.pelvis);
  const belt = new THREE.TorusGeometry(look.waist, 0.024, 8, 28).rotateX(Math.PI / 2).scale(1, 1.35, 0.8);
  put('pelvis', new THREE.Mesh(belt, mats.trim), new THREE.Vector3(0, hips.y + 0.1, hips.z + 0.045));

  const head = point(bones.Head);
  const headRadius = look.height * 0.0585;
  const face = new THREE.Vector3(0, head.y + headRadius * 0.95, head.z + 0.012);
  const mask = new THREE.SphereGeometry(headRadius * 1.1, 20, 12, Math.PI * 0.16, Math.PI * 0.68, Math.PI * 0.2, Math.PI * 0.5).scale(1, 1.14, 1.12);
  put('Head', new THREE.Mesh(mask, mats.armor), face);
  for (const sign of [-1, 1]) {
    const eye = new THREE.Mesh(plate([[-0.026, 0.009], [0.026, 0.004], [0.02, -0.009], [-0.02, -0.006]], 0.004, 0.002), mats.glow);
    eye.scale.x = sign;
    const spot = face.clone().add(new THREE.Vector3(sign * 0.045, 0.012, headRadius * 1.16));
    put('Head', eye, spot, new THREE.Quaternion().setFromEuler(new THREE.Euler(0, sign * 0.42, sign * 0.16)), false);
  }
  for (const part of CRESTS[look.crest](mats.trim)) {
    part.position.multiplyScalar(look.height / 1.83).add(face).y -= 0.06;
    put('Head', part, part.position.clone(), part.quaternion.clone());
  }
  return mats;
}
