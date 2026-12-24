import * as THREE from 'three';

const LINKS = 4;
const CHAINS = [
  { id: 'BackL', angle: Math.PI + 0.62, hem: 0.84 }, { id: 'BackC', angle: Math.PI, hem: 0.7 }, { id: 'BackR', angle: Math.PI - 0.62, hem: 0.84 },
  { id: 'FrontL', angle: 0.5, hem: 1.06 }, { id: 'FrontR', angle: -0.5, hem: 1.06 },
];
const TOP = 1.4;

function rim(angle, y, center) {
  const drop = Math.max(0, (1.5 - y) / 0.8);
  const wide = 0.2 + drop * 0.11;
  const deep = 0.15 + drop * 0.1;
  return [Math.sin(angle) * wide, y, center + Math.cos(angle) * deep];
}

function addChains(glb, worlds, joint, center) {
  const skin = glb.doc.skins[0];
  const inverses = Array.from(glb.read(skin.inverseBindMatrices));
  const slots = {};
  for (const { id, angle, hem } of CHAINS) {
    let parent = joint;
    let above = worlds[joint];
    slots[id] = [];
    for (let i = 0; i < LINKS; i += 1) {
      const y = TOP + ((hem - TOP) * i) / (LINKS - 1);
      const world = new THREE.Matrix4().makeTranslation(...rim(angle, y, center));
      const local = above.clone().invert().multiply(world);
      parent = glb.child(parent, { name: `Mantle${id}${i + 1}`, matrix: local.elements.slice() });
      above = world;
      slots[id].push(skin.joints.push(parent) - 1);
      inverses.push(...world.clone().invert().elements);
    }
  }
  skin.inverseBindMatrices = glb.add(inverses, Float32Array, 'MAT4');
  return slots;
}

function panel(chains, slots, spine, center, [from, to], jag) {
  const columns = 18;
  const rows = 9;
  const vertices = [];
  for (let c = 0; c <= columns; c += 1) {
    const angle = from + ((to - from) * c) / columns;
    const near = chains.map((chain) => ({ chain, gap: Math.abs(chain.angle - angle) })).sort((a, b) => a.gap - b.gap).slice(0, 2);
    const share = near.length > 1 ? near[1].gap / (near[0].gap + near[1].gap || 1) : 1;
    const hem = near[0].chain.hem * share + (near[1]?.chain.hem ?? 0) * (1 - share) + (c % 2 ? jag : 0);
    for (let r = 0; r <= rows; r += 1) {
      const y = 1.53 + ((hem - 1.53) * r) / rows;
      const [x, , z] = y > 1.45 ? rim(angle, y, center).map((v, k) => (k === 1 ? v : k === 0 ? v * (0.55 + (1.53 - y) * 5.6) : center + (v - center) * (0.72 + (1.53 - y) * 3.5))) : rim(angle, y, center);
      const link = Math.max(0, ((TOP - y) / (TOP - near[0].chain.hem)) * (LINKS - 1));
      const low = Math.min(LINKS - 2, Math.floor(link));
      const k = Math.min(1, link - low);
      const [main, side] = [slots[near[0].chain.id], slots[(near[1] ?? near[0]).chain.id]];
      const bind = y > TOP ? [[spine, 1]] : [[main[low], share * (1 - k)], [main[low + 1], share * k], [side[low], (1 - share) * (1 - k)], [side[low + 1], (1 - share) * k]];
      while (bind.length < 4) bind.push([0, 0]);
      vertices.push({ at: [x, y, z], bind });
    }
  }
  const quads = [];
  for (let c = 0; c < columns; c += 1) for (let r = 0; r < rows; r += 1) quads.push({ row: r, column: c, corners: [c * (rows + 1) + r, c * (rows + 1) + r + 1, (c + 1) * (rows + 1) + r, (c + 1) * (rows + 1) + r + 1] });
  return { vertices, quads, rows };
}

export function addMantle(glb, worlds, look) {
  const joint = glb.node('spine_03');
  const center = 0.005;
  const slots = addChains(glb, worlds, joint, center);
  const spine = glb.doc.skins[0].joints.indexOf(joint);
  const back = panel(CHAINS.slice(0, 3), slots, spine, center, [Math.PI - 1.28, Math.PI + 1.28], 0.045);
  const front = panel(CHAINS.slice(3), slots, spine, center, [-1.28, 1.28], 0.035);
  const primitives = [];
  for (const { vertices, quads, rows } of [back, front]) {
    const colorOf = ({ row, column }) => (row === rows - 2 ? look.band : row === rows - 1 ? (column % 2 ? look.stitch : look.mantle) : look.mantle);
    for (const color of new Set(quads.map(colorOf))) {
      const list = quads.filter((q) => colorOf(q) === color);
      const order = new Map();
      const index = list.flatMap(({ corners: [a, b, c, d] }) => [a, b, c, c, b, d]).map((v) => {
        if (!order.has(v)) order.set(v, order.size);
        return order.get(v);
      });
      const used = [...order.keys()].map((v) => vertices[v]);
      primitives.push({
        attributes: {
          POSITION: glb.add(used.flatMap((v) => v.at), Float32Array, 'VEC3'),
          JOINTS_0: glb.add(used.flatMap((v) => v.bind.map(([j]) => j)), Uint8Array, 'VEC4'),
          WEIGHTS_0: glb.add(used.flatMap((v) => v.bind.map(([, w]) => w)), Float32Array, 'VEC4'),
        },
        indices: glb.add(index, Uint16Array, 'SCALAR'),
        material: glb.material(color),
      });
    }
  }
  glb.doc.meshes.push({ name: 'Mantle', primitives });
  const holder = glb.doc.nodes.find((n) => n.name === 'Mannequin');
  glb.child(glb.node('Armature'), { name: 'Mantle', mesh: glb.doc.meshes.length - 1, skin: holder.skin });
  return CHAINS.map(({ id }) => Array.from({ length: LINKS }, (_, i) => `Mantle${id}${i + 1}`));
}
