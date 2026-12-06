// Dessine l'icône de Plume pour la zone de notification, aux tailles qu'utilise Windows
// (16 px à 100 % de mise à l'échelle, 20 px à 125 %, 24 px à 150 %, 32 px à 200 %, etc.).
// Même dessin que brand/svg/plume-icone.svg, avec une plume plus grosse dans l'hexagone pour rester lisible.
// Sans dépendance : anticrénelage par suréchantillonnage, PNG écrit à la main.
// Usage : node outils/icones/notification.cjs src-tauri/icons/tray
const fs = require('fs');
const path = require('path');
const zlib = require('zlib');

const out = process.argv[2];
fs.mkdirSync(out, { recursive: true });

// --- Formes, dans le repère 1000 × 1000 de brand/svg/plume-icone.svg ---
const HEX = [[500, 60], [881.05, 280], [881.05, 720], [500, 940], [118.95, 720], [118.95, 280]];
const HEX_ROUND = 40; // trait de 80 avec jointures arrondies

function cubic(p0, p1, p2, p3, n = 24) {
  const pts = [];
  for (let i = 1; i <= n; i++) {
    const t = i / n, u = 1 - t;
    pts.push([
      u * u * u * p0[0] + 3 * u * u * t * p1[0] + 3 * u * t * t * p2[0] + t * t * t * p3[0],
      u * u * u * p0[1] + 3 * u * u * t * p1[1] + 3 * u * t * t * p2[1] + t * t * t * p3[1],
    ]);
  }
  return pts;
}

// M50 100 C47 80 34.6 60.8 28 44 C26 39 27 32 32 27 L40 18 C45 13 55 13 60 18 L68 27 C73 32 74 39 72 44
// C65.4 60.8 53 80 50 100 Z
// tip : bout de la plume (100 dans le dessin d'origine). Les côtés partent des épaules (28,44) et (72,44)
// dans la direction du bout, puis se creusent pour finir en pointe fine.
function featherLocal(tip = 100) {
  const k = 0.3;
  const pts = [[50, tip]];
  pts.push(...cubic([50, tip], [47, tip - 20], [28 + 22 * k, 44 + (tip - 44) * k], [28, 44]));
  pts.push(...cubic([28, 44], [26, 39], [27, 32], [32, 27]));
  pts.push([40, 18]);
  pts.push(...cubic([40, 18], [45, 13], [55, 13], [60, 18]));
  pts.push([68, 27]);
  pts.push(...cubic([68, 27], [73, 32], [74, 39], [72, 44]));
  pts.push(...cubic([72, 44], [72 - 22 * k, 44 + (tip - 44) * k], [53, tip - 20], [50, tip]).slice(0, -1));
  return pts;
}

// scale(10) translate(50 50) rotate(45) scale(s) translate(-50 -55), avec un décalage dx, dy (repère local)
function featherWorld(s, dx = 0, dy = 0, tip = 92) {
  const a = Math.PI / 4, c = Math.cos(a), sn = Math.sin(a);
  return featherLocal(tip).map(([x, y]) => {
    const lx = (x - 50) * s, ly = (y - 55) * s;
    const rx = lx * c - ly * sn, ry = lx * sn + ly * c;
    return [(rx + 50 + dx) * 10, (ry + 50 + dy) * 10];
  });
}

function slitWorld(s, dx = 0, dy = 0, tip = 100) {
  // Fente jaune de (50,54) à (50, tip - 1), large de 5 en haut et de 0,6 au bout, et rond de rayon 6,5 en (50,50)
  const a = Math.PI / 4, c = Math.cos(a), sn = Math.sin(a);
  const tr = ([x, y]) => {
    const lx = (x - 50) * s, ly = (y - 55) * s;
    return [(lx * c - ly * sn + 50 + dx) * 10, (lx * sn + ly * c + 50 + dy) * 10];
  };
  return { a: tr([50, 54]), b: tr([50, tip - 1]), w0: 2.5 * s * 10, w1: 0.3 * s * 10, dot: tr([50, 50]), r: 6.5 * s * 10 };
}

function inPoly(pts, x, y) {
  let inside = false;
  for (let i = 0, j = pts.length - 1; i < pts.length; j = i++) {
    const [xi, yi] = pts[i], [xj, yj] = pts[j];
    if ((yi > y) !== (yj > y) && x < ((xj - xi) * (y - yi)) / (yj - yi) + xi) inside = !inside;
  }
  return inside;
}

// Position t (0 à 1) du point le plus proche sur le segment, et distance à ce point
function segT(x, y, [ax, ay], [bx, by]) {
  const dx = bx - ax, dy = by - ay;
  const t = Math.max(0, Math.min(1, ((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy)));
  return [t, Math.hypot(x - (ax + t * dx), y - (ay + t * dy))];
}

function distSeg(x, y, a, b) {
  return segT(x, y, a, b)[1];
}

// Dans la fente, qui s'affine du haut (w0) jusqu'au bout (w1)
function inSlit(slit, x, y) {
  const [t, d] = segT(x, y, slit.a, slit.b);
  return d <= slit.w0 + (slit.w1 - slit.w0) * t;
}

function inHex(x, y) {
  if (inPoly(HEX, x, y)) return true;
  for (let i = 0; i < HEX.length; i++) {
    if (distSeg(x, y, HEX[i], HEX[(i + 1) % HEX.length]) <= HEX_ROUND) return true;
  }
  return false;
}

const YELLOW = [0xff, 0xd6, 0x0a];
const INK = [0x14, 0x14, 0x14];

function render(size, variant) {
  const feather = featherWorld(variant.scale, variant.dx, variant.dy, variant.tip);
  const slit = variant.slit ? slitWorld(variant.scale, variant.dx, variant.dy, variant.tip) : null;
  const SS = 16;
  const data = Buffer.alloc(size * size * 4);
  for (let py = 0; py < size; py++) {
    for (let px = 0; px < size; px++) {
      let r = 0, g = 0, b = 0, a = 0;
      for (let sy = 0; sy < SS; sy++) {
        for (let sx = 0; sx < SS; sx++) {
          const x = ((px + (sx + 0.5) / SS) / size) * 1000;
          const y = ((py + (sy + 0.5) / SS) / size) * 1000;
          if (!inHex(x, y)) continue;
          let col = YELLOW;
          if (inPoly(feather, x, y)) {
            col = INK;
            if (slit && (inSlit(slit, x, y) || Math.hypot(x - slit.dot[0], y - slit.dot[1]) <= slit.r)) col = YELLOW;
          }
          r += col[0]; g += col[1]; b += col[2]; a += 1;
        }
      }
      const i = (py * size + px) * 4;
      if (a) {
        data[i] = Math.round(r / a);
        data[i + 1] = Math.round(g / a);
        data[i + 2] = Math.round(b / a);
        data[i + 3] = Math.round((a / (SS * SS)) * 255);
      }
    }
  }
  return data;
}

// --- PNG ---
const CRC = new Uint32Array(256).map((_, n) => {
  let c = n;
  for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
  return c >>> 0;
});
function crc32(buf) {
  let c = 0xffffffff;
  for (const byte of buf) c = CRC[(c ^ byte) & 0xff] ^ (c >>> 8);
  return (c ^ 0xffffffff) >>> 0;
}
function chunk(type, body) {
  const len = Buffer.alloc(4);
  len.writeUInt32BE(body.length);
  const tb = Buffer.concat([Buffer.from(type, 'ascii'), body]);
  const crc = Buffer.alloc(4);
  crc.writeUInt32BE(crc32(tb));
  return Buffer.concat([len, tb, crc]);
}
function png(size, rgba) {
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(size, 0);
  ihdr.writeUInt32BE(size, 4);
  ihdr[8] = 8; ihdr[9] = 6; ihdr[10] = 0; ihdr[11] = 0; ihdr[12] = 0;
  const raw = Buffer.alloc(size * (size * 4 + 1));
  for (let y = 0; y < size; y++) rgba.copy(raw, y * (size * 4 + 1) + 1, y * size * 4, (y + 1) * size * 4);
  return Buffer.concat([
    Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
    chunk('IHDR', ihdr),
    chunk('IDAT', zlib.deflateSync(raw, { level: 9 })),
    chunk('IEND', Buffer.alloc(0)),
  ]);
}

// Plume plus grosse dans l'hexagone (0,78 au lieu de 0,56). La fente et le rond disparaissent à 16 px,
// où ils ne font qu'une tache, et restent à partir de 20 px, où ils font reconnaître la plume.
// La plume est décalée vers le bas à gauche (dx, dy) pour que sa masse, qui est surtout dans sa partie ronde,
// paraisse au centre de l'hexagone. Son bout est un peu plus court (tip) que dans le grand dessin,
// pour laisser de la marge avec le bord de l'hexagone.
const ICONE = (size) => ({ scale: 0.78, dx: -2.5, dy: 2.5, tip: 98, slit: size >= 20 });
const SIZES = [16, 20, 24, 28, 32, 40, 48];

for (const size of SIZES) {
  fs.writeFileSync(path.join(out, `plume-${size}.png`), png(size, render(size, ICONE(size))));
}
console.log(`${SIZES.length} icônes écrites dans ${out}`);
