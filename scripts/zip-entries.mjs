import { inflateRawSync } from 'node:zlib';

const END = 0x06054b50, CENTRAL = 0x02014b50, LOCAL = 0x04034b50;
const END_SIZE = 22, MAX_COMMENT = 0xffff;
const STORED = 0, DEFLATED = 8;

function endRecord(zip) {
  const first = Math.max(0, zip.length - END_SIZE - MAX_COMMENT);
  for (let at = zip.length - END_SIZE; at >= first; at--) if (zip.readUInt32LE(at) === END) return at;
  throw new Error('not a zip file');
}

function content(zip, at, packed, size, method, name) {
  if (zip.readUInt32LE(at) !== LOCAL) throw new Error(`broken zip entry ${name}`);
  const start = at + 30 + zip.readUInt16LE(at + 26) + zip.readUInt16LE(at + 28);
  const raw = zip.subarray(start, start + packed);
  if (method !== STORED && method !== DEFLATED) throw new Error(`unsupported zip method ${method} in ${name}`);
  const data = method === STORED ? raw : inflateRawSync(raw, { maxOutputLength: size || 1 });
  if (data.length !== size) throw new Error(`wrong size for ${name}`);
  return data;
}

export function zipEntries(zip) {
  const end = endRecord(zip);
  const entries = [];
  let at = zip.readUInt32LE(end + 16);
  for (let left = zip.readUInt16LE(end + 10); left > 0; left--) {
    if (zip.readUInt32LE(at) !== CENTRAL) throw new Error('broken zip directory');
    const nameSize = zip.readUInt16LE(at + 28);
    const name = zip.toString('utf8', at + 46, at + 46 + nameSize);
    if (!name.endsWith('/')) {
      entries.push([name, content(zip, zip.readUInt32LE(at + 42), zip.readUInt32LE(at + 20), zip.readUInt32LE(at + 24), zip.readUInt16LE(at + 10), name)]);
    }
    at += 46 + nameSize + zip.readUInt16LE(at + 30) + zip.readUInt16LE(at + 32);
  }
  return entries;
}
