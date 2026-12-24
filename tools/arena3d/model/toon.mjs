import * as THREE from 'three';

const ramp = new THREE.DataTexture(new Uint8Array([70, 150, 225, 255]), 4, 1, THREE.RedFormat);
ramp.minFilter = ramp.magFilter = THREE.NearestFilter;
ramp.needsUpdate = true;

export function toon(color, { rim = 0xffffff, rimPower = 0.35, glow = 0, side = THREE.FrontSide } = {}) {
  const material = new THREE.MeshToonMaterial({ color, gradientMap: ramp, side });
  if (glow) {
    material.emissive = new THREE.Color(color);
    material.emissiveIntensity = glow;
  }
  const uniforms = {
    uRim: { value: new THREE.Color(rim) },
    uRimPower: { value: rimPower },
    uFlash: { value: 0 },
  };
  material.userData = uniforms;
  material.onBeforeCompile = (shader) => {
    Object.assign(shader.uniforms, uniforms);
    shader.fragmentShader = shader.fragmentShader
      .replace('void main() {', 'uniform vec3 uRim; uniform float uRimPower; uniform float uFlash;\nvoid main() {')
      .replace('#include <opaque_fragment>', `
        float rimEdge = 1.0 - saturate(dot(normalize(vViewPosition), normal));
        outgoingLight += uRim * smoothstep(0.55, 0.95, rimEdge) * uRimPower;
        outgoingLight = mix(outgoingLight, vec3(1.0), uFlash);
        #include <opaque_fragment>`);
  };
  return material;
}

const outlines = new Map();

export function outlineMaterial(color, width) {
  const key = `${color}:${width}`;
  if (!outlines.has(key)) {
    const material = new THREE.MeshBasicMaterial({ color, side: THREE.BackSide });
    material.onBeforeCompile = (shader) => {
      shader.vertexShader = shader.vertexShader.replace(
        '#include <begin_vertex>',
        `vec3 transformed = position + normal * ${width.toFixed(4)};`,
      );
    };
    material.customProgramCacheKey = () => `outline${width}`;
    outlines.set(key, material);
  }
  return outlines.get(key);
}

export function withOutline(mesh, color, width) {
  const material = outlineMaterial(color, width);
  let shell;
  if (mesh.isSkinnedMesh) {
    shell = new THREE.SkinnedMesh(mesh.geometry, material);
    shell.bind(mesh.skeleton, mesh.bindMatrix);
    shell.frustumCulled = false;
  } else {
    shell = new THREE.Mesh(mesh.geometry, material);
  }
  mesh.add(shell);
  return mesh;
}
