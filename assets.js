const ASSET_STALL_MS = 30000;

async function readStreamed(response, onChunk) {
  const reader = response.body.getReader();
  const chunks = [];
  let size = 0;
  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    onChunk();
    chunks.push(value);
    size += value.length;
  }
  const out = new Uint8Array(size);
  let offset = 0;
  for (const chunk of chunks) {
    out.set(chunk, offset);
    offset += chunk.length;
  }
  return out;
}

window.ume_fetch_asset = async (path) => {
  const controller = new AbortController();
  let timeout = setTimeout(() => controller.abort(), ASSET_STALL_MS);
  const rearm = () => {
    clearTimeout(timeout);
    timeout = setTimeout(() => controller.abort(), ASSET_STALL_MS);
  };
  try {
    const response = await fetch(new URL(path, document.baseURI), { signal: controller.signal });
    if (!response.ok) throw new Error(`${path}: HTTP ${response.status}`);
    if (!response.body) return new Uint8Array(await response.arrayBuffer());
    return await readStreamed(response, rearm);
  } finally {
    clearTimeout(timeout);
  }
};

let decoder;
let decoderFailed = false;
let decodes = 0;
const decoding = new Map();

function startDecoder() {
  if (decoder || decoderFailed || typeof Worker !== 'function') return decoder;
  try {
    decoder = new Worker('image-decode.js');
  } catch {
    decoderFailed = true;
    return undefined;
  }
  decoder.onmessage = ({ data: { id, image } }) => {
    decoding.get(id)?.resolve(image);
    decoding.delete(id);
  };
  decoder.onerror = () => {
    decoderFailed = true;
    decoder = undefined;
    for (const { bytes, resolve, reject } of decoding.values()) umeDecodeOpaque(bytes).then(resolve, reject);
    decoding.clear();
  };
  return decoder;
}

window.ume_decode_image = (bytes) => {
  const worker = startDecoder();
  if (!worker) return umeDecodeOpaque(bytes);
  return new Promise((resolve, reject) => {
    const id = ++decodes;
    decoding.set(id, { bytes, resolve, reject });
    worker.postMessage({ id, bytes });
  });
};
