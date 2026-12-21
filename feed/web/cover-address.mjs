// SPDX-License-Identifier: AGPL-3.0-only WITH AdditionRef-musicindex-app-store-permission
//
// Gives the address of a cover copy (musicindex ADR 0161 R-COVER-1).
// Browsers run this module directly.

export const DEFAULT_COVER_BASE = "https://musicindex.org/art";

// FIPS 180-4 SHA-256 round constants.
const ROUND_CONSTANTS = [
  0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
  0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
  0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
  0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
  0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
  0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
  0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
  0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

function rotateRight(word, bits) {
  return (word >>> bits) | (word << (32 - bits));
}

export function coverKey(coverUrl) {
  const bytes = new TextEncoder().encode(coverUrl);
  const padded = new Uint8Array(Math.ceil((bytes.length + 9) / 64) * 64);
  padded.set(bytes);
  padded[bytes.length] = 0x80;
  const blocks = new DataView(padded.buffer);
  // The last two big-endian words contain the bit length.
  const bitLength = bytes.length * 8;
  blocks.setUint32(padded.length - 8, Math.floor(bitLength / 2 ** 32));
  blocks.setUint32(padded.length - 4, bitLength);

  const state = new Uint32Array([
    0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
    0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
  ]);
  const words = new Uint32Array(64);
  for (let offset = 0; offset < padded.length; offset += 64) {
    for (let i = 0; i < 16; i++) {
      words[i] = blocks.getUint32(offset + i * 4);
    }
    for (let i = 16; i < 64; i++) {
      const x = words[i - 15];
      const y = words[i - 2];
      const sigma0 = rotateRight(x, 7) ^ rotateRight(x, 18) ^ (x >>> 3);
      const sigma1 = rotateRight(y, 17) ^ rotateRight(y, 19) ^ (y >>> 10);
      words[i] = words[i - 16] + sigma0 + words[i - 7] + sigma1;
    }

    let [a, b, c, d, e, f, g, h] = state;
    for (let i = 0; i < 64; i++) {
      const sum1 = rotateRight(e, 6) ^ rotateRight(e, 11) ^ rotateRight(e, 25);
      const choose = (e & f) ^ (~e & g);
      const t1 = h + sum1 + choose + ROUND_CONSTANTS[i] + words[i];
      const sum0 = rotateRight(a, 2) ^ rotateRight(a, 13) ^ rotateRight(a, 22);
      const majority = (a & b) ^ (a & c) ^ (b & c);
      const t2 = sum0 + majority;

      h = g;
      g = f;
      f = e;
      e = (d + t1) >>> 0;
      d = c;
      c = b;
      b = a;
      a = (t1 + t2) >>> 0;
    }
    state[0] += a;
    state[1] += b;
    state[2] += c;
    state[3] += d;
    state[4] += e;
    state[5] += f;
    state[6] += g;
    state[7] += h;
  }

  return Array.from(state.subarray(0, 4), (word) => word.toString(16).padStart(8, "0")).join("");
}

function addressError(code) {
  return Object.assign(new Error("Invalid cover base."), { code });
}

function privateIpv4(host) {
  const parts = host.split(".");
  if (parts.length !== 4 || parts.some((part) => !/^(0|[1-9][0-9]{0,2})$/.test(part) || Number(part) > 255)) {
    return false;
  }
  const [first, second] = parts.map(Number);
  return first === 10 || first === 127 ||
    (first === 172 && second >= 16 && second <= 31) ||
    (first === 192 && second === 168);
}

// Applies the address check of musicindex ADR 0157.
export function checkBase(text) {
  const http = text.startsWith("http://");
  if (!http && !text.startsWith("https://")) {
    throw addressError("scheme");
  }
  if (/[?#\x00-\x20\x7f]/.test(text)) {
    throw addressError("form");
  }
  const authority = text.slice(http ? 7 : 8).split("/", 1)[0];
  if (authority.includes("@") || authority.includes("\\")) {
    throw addressError("form");
  }

  let port;
  let isPrivate;
  if (authority.startsWith("[")) {
    const parts = /^\[([0-9a-fA-F:.]+)\](?::(.*))?$/.exec(authority);
    if (!parts) {
      throw addressError("form");
    }
    const [, host] = parts;
    port = parts[2];
    let address;
    try {
      address = new URL(`https://[${host}]/`).hostname.slice(1, -1);
    } catch {
      throw addressError("form");
    }
    isPrivate = address === "::1" || /^f[cd][0-9a-f]{2}:/.test(address);
  } else {
    const parts = /^((?:[A-Za-z0-9._\-]|[^\x00-\x7f])+)(?::(.*))?$/u.exec(authority);
    if (!parts) {
      throw addressError("form");
    }
    const [, host] = parts;
    port = parts[2];
    isPrivate = privateIpv4(host);
  }

  if (port !== undefined && (!/^[0-9]{1,5}$/.test(port) || Number(port) < 1 || Number(port) > 65535)) {
    throw addressError("form");
  }
  if (http && !isPrivate) {
    throw addressError("not_private");
  }
  return text.endsWith("/") ? text.slice(0, -1) : text;
}

export function coverAddress(base, coverUrl, side) {
  const normalizedBase = checkBase(base);
  if (side !== 192 && side !== 512) {
    throw new Error("Invalid cover side.");
  }
  return `${normalizedBase}/v1/${coverKey(coverUrl)}/${side}.webp`;
}
