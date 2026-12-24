import * as THREE from 'three';

const { PI } = Math;
export const at = (geometry, x, y, z, rx = 0, ry = 0, rz = 0) => geometry.applyMatrix4(
  new THREE.Matrix4().compose(new THREE.Vector3(x, y, z), new THREE.Quaternion().setFromEuler(new THREE.Euler(rx, ry, rz)), new THREE.Vector3(1, 1, 1)),
);
export const mirrored = (geometry) => {
  const flipped = geometry.index ? geometry.toNonIndexed() : geometry.clone();
  return flipped.scale(-1, 1, 1);
};
export function slab(points, depth, curves = false) {
  const shape = new THREE.Shape();
  if (curves) {
    shape.moveTo(...points[0]);
    shape.splineThru([...points.slice(1), points[0]].map(([x, y]) => new THREE.Vector2(x, y)));
  } else points.forEach(([x, y], i) => (i ? shape.lineTo(x, y) : shape.moveTo(x, y)));
  const geometry = new THREE.ExtrudeGeometry(shape, { depth, bevelEnabled: true, bevelSize: 0.004, bevelThickness: 0.004, bevelSegments: 1, curveSegments: 8 });
  return geometry.translate(0, 0, -depth / 2);
}

export function maskParts(look, y, z) {
  const parts = [];
  const put = (geometry, color, glow) => parts.push({ joint: 'Head', geometry, color, glow });
  put(at(new THREE.SphereGeometry(0.136, 16, 11).scale(0.98, 1.12, 1.05), 0, y, z - 0.012), look.mantle);
  put(at(new THREE.SphereGeometry(0.128, 14, 8, 0, PI, PI * 0.12, PI * 0.72).scale(1.02, 1.1, 0.98), 0, y - 0.004, z + 0.02), look.mask);
  for (const s of [-1, 1]) {
    const disc = at(new THREE.CylinderGeometry(0.066, 0.05, 0.03, 16), s * 0.055, y + 0.018, z + 0.132, PI / 2, 0, -s * 0.42);
    put(disc, look.disc);
    put(at(new THREE.CylinderGeometry(0.036, 0.036, 0.016, 14), s * 0.06, y + 0.02, z + 0.152, PI / 2, 0, -s * 0.42), look.eye, true);
    put(at(new THREE.CylinderGeometry(0.015, 0.015, 0.012, 10), s * 0.064, y + 0.02, z + 0.162, PI / 2, 0, -s * 0.42), look.pupil);
    const tuft = slab([[-0.03, 0], [0.035, 0], [0.05, 0.08], [0.02, 0.2], [-0.012, 0.1]], 0.026);
    put(at(tuft, s * 0.075, y + 0.09, z + 0.03, -0.55, s > 0 ? 0 : PI, s > 0 ? -0.42 : 0.42), look.mask);
  }
  put(at(new THREE.ConeGeometry(0.026, 0.1, 6), 0, y - 0.035, z + 0.158, PI * 0.88, 0, 0), look.beak);
  return parts;
}

export function gearParts(look, p) {
  const parts = [];
  const put = (joint, geometry, color, glow) => parts.push({ joint, geometry, color, glow });
  put('pelvis', at(new THREE.TorusGeometry(0.15, 0.03, 7, 20).scale(1.08, 0.84, 1.5), 0, p.pelvis.y + 0.09, p.pelvis.z + 0.045, PI / 2), look.belt);
  put('pelvis', at(new THREE.CylinderGeometry(0.052, 0.052, 0.03, 8), 0, p.pelvis.y + 0.09, p.pelvis.z + 0.19, PI / 2), look.metal);
  for (const [side, s] of [['l', 1], ['r', -1]]) {
    const arm = p[`lowerarm_${side}`];
    const hand = p[`hand_${side}`];
    for (const [t, r] of [[0.3, 0.062], [0.55, 0.057], [0.8, 0.05]]) {
      const x = arm.x + (hand.x - arm.x) * t;
      put(`lowerarm_${side}`, at(new THREE.CylinderGeometry(r, r * 0.94, 0.05, 10), x, arm.y, arm.z, 0, 0, s * PI / 2), look.stitch);
    }
    const shin = p[`calf_${side}`];
    put(`calf_${side}`, at(new THREE.CylinderGeometry(0.092, 0.08, 0.07, 10, 1, false), shin.x, shin.y - 0.09, shin.z - 0.015), look.band);
    put(`thigh_${side}`, at(new THREE.SphereGeometry(0.105, 10, 6).scale(1, 1.7, 1.05), p[`thigh_${side}`].x * 1.08, p[`thigh_${side}`].y - 0.13, p[`thigh_${side}`].z), look.body.trousers);
  }
  return parts;
}

const FEATHER = [[-0.022, 0.1], [-0.05, 0.3], [-0.078, 0.62], [-0.06, 0.95], [0.012, 1.17], [0.052, 0.98], [0.03, 0.9], [0.074, 0.8], [0.046, 0.7], [0.08, 0.58], [0.046, 0.48], [0.064, 0.36], [0.032, 0.26], [0.022, 0.1]];

export function bladeParts(look) {
  const grown = FEATHER.map(([x, y]) => [x < 0 ? x - 0.013 : x, y > 1 ? y + 0.02 : y]);
  return [
    { geometry: slab(FEATHER, 0.014), color: look.blade },
    { geometry: slab(grown, 0.004), color: look.edge, glow: true },
    { geometry: slab([[-0.008, 0.1], [-0.014, 0.6], [0, 1.06], [0.01, 0.6], [0.008, 0.1]], 0.026), color: look.spine },
    { geometry: at(new THREE.TorusGeometry(0.05, 0.012, 6, 14).scale(1, 1, 1), 0, 0.09, 0, PI / 2), color: look.metal },
    { geometry: at(new THREE.CylinderGeometry(0.018, 0.02, 0.24, 8), 0, -0.03, 0), color: look.grip },
    { geometry: at(new THREE.SphereGeometry(0.03, 8, 6), 0, -0.16, 0), color: look.metal },
  ];
}
