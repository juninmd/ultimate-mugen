import * as THREE from 'three';
import { toon, withOutline } from './toon.mjs';

const SHAPES = {
  saber(shape) {
    shape.moveTo(-0.025, 0.1);
    shape.quadraticCurveTo(-0.03, 0.6, -0.14, 1.2);
    shape.quadraticCurveTo(0.04, 0.95, 0.05, 0.55);
    shape.quadraticCurveTo(0.055, 0.3, 0.035, 0.1);
  },
  cleaver(shape) {
    shape.moveTo(-0.035, 0.1);
    shape.lineTo(-0.045, 1.0);
    shape.lineTo(0.02, 1.16);
    shape.lineTo(0.1, 0.98);
    shape.lineTo(0.075, 0.32);
    shape.lineTo(0.045, 0.22);
    shape.lineTo(0.04, 0.1);
  },
};

export const BLADE = { base: 0.16, tip: 1.16 };

function bladeGeometry(kind, depth) {
  const shape = new THREE.Shape();
  SHAPES[kind](shape);
  shape.closePath();
  const geometry = new THREE.ExtrudeGeometry(shape, {
    depth, bevelEnabled: true, bevelSize: 0.012, bevelThickness: 0.006, bevelSegments: 1, curveSegments: 10,
  });
  geometry.translate(0, 0, -depth / 2);
  return geometry;
}

export function buildWeapon(look) {
  const weapon = new THREE.Group();
  const steel = withOutline(new THREE.Mesh(bladeGeometry(look.blade, 0.014), toon(0xe9f0f2, { rim: look.glow, rimPower: 0.9 })), look.outline, 0.006);
  const edge = new THREE.Mesh(bladeGeometry(look.blade, 0.004), new THREE.MeshBasicMaterial({ color: look.glow }));
  edge.scale.set(1.14, 1.01, 1);
  steel.scale.x = 0.86;
  const metal = toon(look.trim, { rim: 0xffffff });
  const guard = withOutline(new THREE.Mesh(new THREE.BoxGeometry(0.17, 0.035, 0.05), metal), look.outline, 0.006);
  guard.position.y = 0.1;
  const grip = withOutline(new THREE.Mesh(new THREE.CylinderGeometry(0.017, 0.019, 0.24, 8), toon(look.cloth)), look.outline, 0.005);
  grip.position.y = -0.02;
  const pommel = new THREE.Mesh(new THREE.OctahedronGeometry(0.03), metal);
  pommel.position.y = -0.15;
  weapon.add(steel, edge, guard, grip, pommel);
  weapon.userData.edge = edge;
  return weapon;
}
