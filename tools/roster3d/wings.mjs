import { at, mirrored, slab } from './parts.mjs';

export function wingParts(look, y, z) {
  const parts = [];
  for (let i = 0; i < 6; i += 1) {
    const length = 0.74 - i * 0.075;
    const quill = slab([[-0.035, 0], [0.035, 0], [0.058, length * 0.62], [0.012, length], [-0.042, length * 0.7]], 0.012);
    const feather = at(quill, 0.05 + i * 0.012, y - i * 0.035, z - 0.02 - i * 0.012, -1.02 - i * 0.2, 0.32, -0.62 - i * 0.05);
    const color = i % 2 ? look.band : look.mantle;
    parts.push({ joint: 'spine_03', geometry: feather, color }, { joint: 'spine_03', geometry: mirrored(feather), color });
  }
  return parts;
}
