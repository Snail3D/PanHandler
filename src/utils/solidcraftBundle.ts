/**
 * PanHandler → SolidCraft bundle builder (pure; no React Native imports).
 *
 * One measurement session becomes three files that SolidCraft opens at true millimetre
 * scale with nothing installed:
 *
 *   <name>.dxf               geometry in mm, Y flipped for CAD, coin circle on its own layer
 *   <name>-trace.svg         the photo at 1:1 under the traced geometry (trace reference)
 *   <name>.solidcraft.json   a `solidcraft-cli run` script: sketch → extrude → parametric
 *                            scale driven by `coin_d`, so changing the coin type rescales
 *                            the whole part and the thickness stays put
 *
 * Coordinate facts this depends on (DimensionOverlay.placePoint, CoinCalibration.handleLockIn):
 *   - CompletedMeasurement.points are ORIGINAL IMAGE PIXELS (screen → image via zoom).
 *   - calibration.pixelsPerUnit converts image pixels to calibration.unit (mm in coin mode).
 *   - coinCircle is {centerX, centerY, radius} in original image pixels.
 */

import type { CoinCircle, CompletedMeasurement } from '../state/measurementStore';

export interface BoundsMm {
  minX: number;
  minY: number;
  maxX: number;
  maxY: number;
}

export interface SolidCraftExportInput {
  imageWidth: number;
  imageHeight: number;
  pixelsPerUnit: number;
  unit: string;
  coinCircle: CoinCircle | null;
  measurements: CompletedMeasurement[];
  label?: string | null;
  /** Extrude thickness in mm for the generated build script. */
  thicknessMm?: number;
}

export interface SolidCraftExportBundle {
  name: string;
  dxf: string;
  svg: string;
  script: string;
  /** mm per image pixel. */
  mmPerPixel: number;
  boundsMm: BoundsMm;
  coinMm: { name: string; diameterMm: number; tracedDiameterMm: number; centerMm: { x: number; y: number } } | null;
  curves: number;
}

export const LAYER_OUTLINE = 'OUTLINE';
export const LAYER_CALIBRATION = 'CALIBRATION';

const TO_MM: Record<string, number> = {
  mm: 1,
  cm: 10,
  in: 25.4,
  m: 1000,
  ft: 304.8,
  km: 1000000,
  mi: 1609344,
};

function safeName(raw: string | null | undefined): string {
  const cleaned = (raw ?? 'PanHandler')
    .replace(/[^\w .-]+/g, '')
    .trim()
    .replace(/\s+/g, '_')
    .slice(0, 48);
  return cleaned || 'PanHandler';
}

interface Prim {
  kind: 'line' | 'circle' | 'poly';
  layer: string;
  /** mm, CAD orientation (Y up). */
  pts: { x: number; y: number }[];
  r?: number;
  closed?: boolean;
  note?: string;
}

/** Image pixel → CAD millimetres, Y flipped (image Y grows down, CAD Y grows up). */
function project(mmPerPixel: number, imageHeight: number) {
  return (px: number, py: number) => ({ x: px * mmPerPixel, y: (imageHeight - py) * mmPerPixel });
}

function primitives(input: SolidCraftExportInput, mmPerPixel: number): Prim[] {
  const proj = project(mmPerPixel, input.imageHeight);
  const out: Prim[] = [];

  if (input.coinCircle) {
    out.push({
      kind: 'circle',
      layer: LAYER_CALIBRATION,
      pts: [proj(input.coinCircle.centerX, input.coinCircle.centerY)],
      r: input.coinCircle.radius * mmPerPixel,
      note: `coin=${input.coinCircle.coinName} dia=${input.coinCircle.coinDiameter}`,
    });
  }

  for (const m of input.measurements) {
    if (m.calibrationMode === 'map') continue; // map-scale sessions are not parts
    const pts = m.points.map((p) => proj(p.x, p.y));
    if (!pts.length) continue;
    const note = m.label ?? undefined;

    switch (m.mode) {
      case 'circle': {
        if (pts.length < 2) break;
        const r = Math.hypot(pts[1].x - pts[0].x, pts[1].y - pts[0].y);
        if (r > 0) out.push({ kind: 'circle', layer: LAYER_OUTLINE, pts: [pts[0]], r, note });
        break;
      }
      case 'rectangle':
        if (pts.length >= 3) out.push({ kind: 'poly', layer: LAYER_OUTLINE, pts, closed: true, note });
        break;
      case 'polygon':
      case 'freehand':
        if (pts.length >= 3) {
          out.push({ kind: 'poly', layer: LAYER_OUTLINE, pts, closed: m.isClosed !== false, note });
        } else if (pts.length === 2) {
          out.push({ kind: 'line', layer: LAYER_OUTLINE, pts, note });
        }
        break;
      default:
        // distance / angle: each leg is a real edge
        for (let i = 1; i < pts.length; i++) {
          out.push({ kind: 'line', layer: LAYER_OUTLINE, pts: [pts[i - 1], pts[i]], note });
        }
        break;
    }
  }

  return out;
}

function boundsOf(prims: Prim[]): BoundsMm {
  let minX = Infinity;
  let minY = Infinity;
  let maxX = -Infinity;
  let maxY = -Infinity;
  for (const p of prims) {
    if (p.kind === 'circle') {
      const r = p.r ?? 0;
      minX = Math.min(minX, p.pts[0].x - r);
      maxX = Math.max(maxX, p.pts[0].x + r);
      minY = Math.min(minY, p.pts[0].y - r);
      maxY = Math.max(maxY, p.pts[0].y + r);
    } else {
      for (const pt of p.pts) {
        minX = Math.min(minX, pt.x);
        maxX = Math.max(maxX, pt.x);
        minY = Math.min(minY, pt.y);
        maxY = Math.max(maxY, pt.y);
      }
    }
  }
  if (!Number.isFinite(minX)) return { minX: 0, minY: 0, maxX: 0, maxY: 0 };
  return { minX, minY, maxX, maxY };
}

const n = (v: number) => (Math.abs(v) < 1e-9 ? '0' : Number(v.toFixed(4)).toString());

/**
 * DXF R12 with $INSUNITS=4 (mm). Labels travel as 999 comments, never as TEXT entities:
 * SolidCraft explodes TEXT into glyph curves on import, which would become real geometry.
 */
function toDxf(prims: Prim[], header: string[]): string {
  const h = ['0', 'SECTION', '2', 'HEADER', '9', '$ACADVER', '1', 'AC1009', '9', '$INSUNITS', '70', '4', '9', '$MEASUREMENT', '70', '1'];
  for (const line of header) h.push('999', line.replace(/\n/g, ' '));
  h.push('0', 'ENDSEC');

  const layers = Array.from(new Set(prims.map((p) => p.layer)));
  const tables = ['0', 'SECTION', '2', 'TABLES', '0', 'TABLE', '2', 'LAYER', '70', String(layers.length)];
  for (const [i, name] of layers.entries()) {
    tables.push('0', 'LAYER', '2', name, '70', '0', '62', String(i === 1 ? 2 : 7), '6', 'CONTINUOUS');
  }
  tables.push('0', 'ENDTAB', '0', 'ENDSEC');

  const ents: string[] = ['0', 'SECTION', '2', 'ENTITIES'];
  for (const p of prims) {
    if (p.note) ents.push('999', p.note.replace(/\n/g, ' '));
    if (p.kind === 'circle') {
      ents.push('0', 'CIRCLE', '8', p.layer, '10', n(p.pts[0].x), '20', n(p.pts[0].y), '40', n(p.r ?? 0));
    } else if (p.kind === 'line') {
      ents.push('0', 'LINE', '8', p.layer, '10', n(p.pts[0].x), '20', n(p.pts[0].y), '30', '0', '11', n(p.pts[1].x), '21', n(p.pts[1].y), '31', '0');
    } else {
      ents.push('0', 'LWPOLYLINE', '8', p.layer, '90', String(p.pts.length), '70', p.closed ? '1' : '0');
      for (const pt of p.pts) ents.push('10', n(pt.x), '20', n(pt.y));
    }
  }
  ents.push('0', 'ENDSEC', '0', 'EOF');

  return [...h, ...tables, ...ents].join('\n') + '\n';
}

/**
 * SVG whose width/height are in mm and whose user unit is 1 mm, so `canvas.insert`
 * (photo underlay) and `sketch.insert_svg` (geometry) both land 1:1.
 */
function toSvg(prims: Prim[], b: BoundsMm, photoBase64: string | null, photoMime: string): string {
  const pad = 2;
  const vbX = b.minX - pad;
  const vbY = -(b.maxY + pad);
  const w = b.maxX - b.minX + pad * 2;
  const h = b.maxY - b.minY + pad * 2;
  const fy = (y: number) => -y;

  const parts = [
    `<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="${n(w)}mm" height="${n(h)}mm" viewBox="${n(vbX)} ${n(vbY)} ${n(w)} ${n(h)}">`,
  ];
  if (photoBase64) {
    parts.push(
      `<image x="${n(vbX)}" y="${n(vbY)}" width="${n(w)}" height="${n(h)}" preserveAspectRatio="none" xlink:href="data:${photoMime};base64,${photoBase64}"/>`,
    );
  }
  for (const p of prims) {
    const stroke = p.layer === LAYER_CALIBRATION ? '#f5b800' : '#00d47e';
    const sw = Math.max(0.05, Math.min(w, h) * 0.002);
    if (p.kind === 'circle') {
      parts.push(`<circle cx="${n(p.pts[0].x)}" cy="${n(fy(p.pts[0].y))}" r="${n(p.r ?? 0)}" fill="none" stroke="${stroke}" stroke-width="${n(sw)}"/>`);
    } else if (p.kind === 'line') {
      parts.push(
        `<line x1="${n(p.pts[0].x)}" y1="${n(fy(p.pts[0].y))}" x2="${n(p.pts[1].x)}" y2="${n(fy(p.pts[1].y))}" stroke="${stroke}" stroke-width="${n(sw)}"/>`,
      );
    } else {
      const path = p.pts.map((pt, i) => `${i ? 'L' : 'M'}${n(pt.x)} ${n(fy(pt.y))}`).join(' ');
      parts.push(`<path d="${path}${p.closed ? ' Z' : ''}" fill="none" stroke="${stroke}" stroke-width="${n(sw)}"/>`);
    }
  }
  parts.push('</svg>');
  return parts.join('\n');
}

interface ScriptInput {
  dxfName: string;
  coinName: string | null;
  coinDiameterMm: number;
  tracedDiameterMm: number;
  coinCenterMm: { x: number; y: number } | null;
  thicknessMm: number;
}

/**
 * The build script for `solidcraft-cli run <file> --save part.sc`.
 *
 * `coin_d` is the user parameter: `solid.scale` multiplies X and Y by coin_d / traced
 * diameter and leaves Z alone, so changing the coin type rescales the part about the
 * traced coin centre and the thickness never changes.
 */
function toScript(input: ScriptInput): string {
  const commands: unknown[] = [
    { command: 'sketch.create', params: { plane: 'XY', name: 'PanHandler' } },
    { command: 'sketch.insert_dxf', params: { path: input.dxfName } },
  ];

  const parametric = input.coinDiameterMm > 0 && input.tracedDiameterMm > 0;
  if (parametric) {
    // The coin circle is a reference, not a part: construction keeps it out of the solid.
    commands.push(
      { command: 'sketch.construction', params: { curves: ['c1'], value: true } },
      {
        command: 'sketch.dimension',
        params: {
          entities: ['c1'],
          type: 'diameter',
          value: `coin_d = ${input.coinDiameterMm.toFixed(2)} mm`,
        },
      },
    );
  }

  commands.push(
    { command: 'parameters.change', params: { name: 'thickness', expression: `${input.thicknessMm} mm` } },
    { command: 'sketch.finish', params: {} },
    { command: 'solid.extrude', params: { distance: 'thickness' } },
  );

  if (parametric) {
    const factor = `coin_d / ${input.tracedDiameterMm.toFixed(4)} mm`;
    const c = input.coinCenterMm ?? { x: 0, y: 0 };
    commands.push({
      command: 'solid.scale',
      params: {
        bodies: ['Body1'],
        factors: [factor, factor, 1],
        origin: [Number(c.x.toFixed(4)), Number(c.y.toFixed(4)), 0],
        name: 'CoinScale',
      },
    });
  }

  return JSON.stringify(
    {
      commands,
      panhandler: {
        coin: input.coinName,
        coin_diameter_mm: input.coinDiameterMm,
        traced_coin_diameter_mm: Number(input.tracedDiameterMm.toFixed(4)),
        thickness_mm: input.thicknessMm,
        params: { coin_d: `${input.coinDiameterMm} mm`, thickness: `${input.thicknessMm} mm` },
        note: 'Set coin_d to the real coin diameter to rescale the whole part; thickness is unaffected.',
      },
    },
    null,
    2,
  );
}

export function buildBundle(
  input: SolidCraftExportInput,
  photo: { base64: string | null; mime: string } = { base64: null, mime: 'image/jpeg' },
): SolidCraftExportBundle {
  const unitToMm = TO_MM[input.unit] ?? 1;
  const mmPerPixel = unitToMm / input.pixelsPerUnit;
  const prims = primitives(input, mmPerPixel);
  const boundsMm = boundsOf(prims);
  const name = safeName(input.label);
  const coinDiameterMm = input.coinCircle?.coinDiameter ?? 0;
  const tracedDiameterMm = input.coinCircle ? input.coinCircle.radius * 2 * mmPerPixel : 0;
  const coinCenterMm = input.coinCircle
    ? project(mmPerPixel, input.imageHeight)(input.coinCircle.centerX, input.coinCircle.centerY)
    : null;

  const dxf = toDxf(prims, [
    `PANHANDLER name=${name}`,
    `coin=${input.coinCircle?.coinName ?? 'none'} dia_mm=${coinDiameterMm}`,
    `mm_per_pixel=${mmPerPixel.toFixed(6)}`,
    `image_px=${input.imageWidth}x${input.imageHeight}`,
  ]);

  return {
    name,
    dxf,
    svg: toSvg(prims, boundsMm, photo.base64, photo.mime),
    script: toScript({
      dxfName: `${name}.dxf`,
      coinName: input.coinCircle?.coinName ?? null,
      coinDiameterMm,
      tracedDiameterMm,
      coinCenterMm,
      thicknessMm: input.thicknessMm ?? 3,
    }),
    mmPerPixel,
    boundsMm,
    coinMm: input.coinCircle && coinCenterMm
      ? { name: input.coinCircle.coinName, diameterMm: coinDiameterMm, tracedDiameterMm, centerMm: coinCenterMm }
      : null,
    curves: prims.length,
  };
}
