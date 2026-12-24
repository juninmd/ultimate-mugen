import { MeshoptSimplifier } from 'meshoptimizer';

const REGIONS = [
  [/^(ball|foot|calf)/, 'boots'],
  [/^thigh|^pelvis/, 'trousers'],
  [/^(hand|index|middle|ring|pinky|thumb)/, 'gloves'],
  [/^lowerarm/, 'wraps'],
  [/^(Head|neck)/, 'hood'],
];
const regionOf = (bone) => REGIONS.find(([pattern]) => pattern.test(bone))?.[1] ?? 'shirt';

export async function paintBody(glb, colors, keep) {
  await MeshoptSimplifier.ready;
  const holder = glb.doc.nodes.find((n) => n.name === 'Mannequin');
  const skin = glb.doc.skins[holder.skin];
  const names = skin.joints.map((j) => glb.doc.nodes[j].name);
  const mesh = glb.doc.meshes[holder.mesh];
  const painted = [];
  for (const primitive of mesh.primitives) {
    const positions = glb.read(primitive.attributes.POSITION);
    const joints = glb.read(primitive.attributes.JOINTS_0);
    const weights = glb.read(primitive.attributes.WEIGHTS_0);
    const full = new Uint32Array(glb.read(primitive.indices));
    const target = Math.floor((full.length * keep) / 3) * 3;
    const [indices] = MeshoptSimplifier.simplify(full, positions, 3, target, 0.02, ['Prune']);
    const regions = new Map();
    for (let i = 0; i < indices.length; i += 3) {
      const v = indices[i];
      const lane = [0, 1, 2, 3].reduce((best, k) => (weights[v * 4 + k] > weights[v * 4 + best] ? k : best), 0);
      const region = regionOf(names[joints[v * 4 + lane]]);
      if (!regions.has(region)) regions.set(region, []);
      regions.get(region).push(indices[i], indices[i + 1], indices[i + 2]);
    }
    for (const [region, list] of regions) painted.push(part(glb, primitive, positions, joints, weights, list, colors[region]));
  }
  mesh.primitives = painted;
}

function part(glb, primitive, positions, joints, weights, list, color) {
  const order = new Map();
  const indices = list.map((v) => {
    if (!order.has(v)) order.set(v, order.size);
    return order.get(v);
  });
  const pick = (values, lanes) => [...order.keys()].flatMap((v) => Array.from(values.subarray(v * lanes, v * lanes + lanes)));
  return {
    attributes: {
      POSITION: glb.add(pick(positions, 3), Float32Array, 'VEC3'),
      JOINTS_0: glb.add(pick(joints, 4), joints.constructor, 'VEC4'),
      WEIGHTS_0: glb.add(pick(weights, 4), weights.constructor, 'VEC4'),
    },
    indices: glb.add(indices, Uint16Array, 'SCALAR'),
    material: glb.material(color),
  };
}
