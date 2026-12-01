// PanHandler for the web — the iOS app's flow and look.
//   quote → camera → calibrate (match the coin) → measure → share / SolidCraft
//
// Geometry, formatting, snapping, polygon detection and the SolidCraft bundle all come from
// the Rust core in WebAssembly. This file is the screen plumbing.

import init, {
  build_bundle_json,
  detect_polygon_json,
  fit_coin_json,
  capture_json,
  haptic_json,
  level_json,
  verbal_scale_json,
  read_session_json,
  snap_json,
  theme_json,
} from './wasm/panhandler.js?v=BUILD';

const $ = (id) => document.getElementById(id);

const MODES = ['rectangle', 'circle', 'angle', 'freehand'];
const NEEDED = { distance: 2, angle: 3, circle: 2, rectangle: 2, freehand: 0 };

// Mirrors MEASUREMENT_COLORS so the mode row can light up before a measurement exists.
const MODE_TINT = {
  distance: { main: '#3B82F6', glow: '#60A5FA' },
  angle: { main: '#10B981', glow: '#34D399' },
  circle: { main: '#EF4444', glow: '#F87171' },
  rectangle: { main: '#DC2626', glow: '#F87171' },
  freehand: { main: '#10B981', glow: '#34D399' },
  polygon: { main: '#F97316', glow: '#FB923C' },
};

const state = {
  image: null,
  coins: [],
  quotes: [],
  coin: null,
  coinCircle: null,
  pxPerMm: 0,
  theme: null,
  mode: 'rectangle',
  points: [],
  measurements: [],
  cursor: null,
  snapped: false,
  dragging: false,
  dragStart: null,
  unitSystem: 'metric',
  // Photo transform, as ZoomableImageV2 holds it: translate → scale → rotate.
  transform: { scale: 1, translateX: 0, translateY: 0, rotation: 0 },
  // Points being dragged by a pinch/pan, in screen space.
  pointers: new Map(),
  gesture: null,
  view: { scale: 1, offsetX: 0, offsetY: 0, dpr: 1 },
  labelTarget: null,
  bundle: null,
  // Live camera
  stream: null,
  // Rolling samples for the app's stability check.
  recentTilts: [],
  recentAccel: [],
  holdingShutter: false,
  // Map-scale calibration, when the user is not using a coin.
  mapScale: null,
};

// ---------------------------------------------------------------- screens

function show(id) {
  for (const s of document.querySelectorAll('.screen')) s.classList.toggle('active', s.id === id);
}
/** The app's haptics, replayed through the Vibration API where it exists. */
function buzz(kind) {
  try {
    const r = JSON.parse(haptic_json(kind));
    if (r.ok && navigator.vibrate) navigator.vibrate(r.vibrate);
  } catch { /* no vibration: silent */ }
}

const openSheet = (id) => $(id).classList.add('open');
const closeSheet = (id) => $(id).classList.remove('open');

// ---------------------------------------------------------------- theme

function applyTheme(index) {
  const t = JSON.parse(theme_json(index));
  state.theme = t;
  const root = document.documentElement.style;
  root.setProperty('--crosshair', t.crosshair.main);
  root.setProperty('--crosshair-glow', t.crosshair.glow);
  root.setProperty('--bubble', t.bubble.main);
  root.setProperty('--bubble-glow', t.bubble.glow);
  root.setProperty('--shutter', t.shutter.main);
  root.setProperty('--shutter-glow', t.shutter.glow);
}

// ---------------------------------------------------------------- canvas geometry

function loadImage(file) {
  return new Promise((resolve, reject) => {
    const url = URL.createObjectURL(file);
    const img = new Image();
    img.onload = () => resolve(img);
    img.onerror = reject;
    img.src = url;
  });
}

function layoutCanvas(canvas) {
  const img = state.image;
  if (!img) return;
  const rect = canvas.getBoundingClientRect();
  const dpr = Math.min(3, window.devicePixelRatio || 1);
  canvas.width = Math.round(rect.width * dpr);
  canvas.height = Math.round(rect.height * dpr);

  const contain = Math.min(rect.width / img.width, rect.height / img.height);
  const t = state.transform;
  const scale = contain * t.scale;
  state.view = {
    // The fitted scale, so screen = image * scale * zoom + offset.
    base: contain,
    scale,
    offsetX: (rect.width - img.width * scale) / 2 + t.translateX,
    offsetY: (rect.height - img.height * scale) / 2 + t.translateY,
    dpr,
  };
}

const toCanvas = (p) => ({
  x: state.view.offsetX + p.x * state.view.scale,
  y: state.view.offsetY + p.y * state.view.scale,
});

function toImage(clientX, clientY, canvas) {
  const rect = canvas.getBoundingClientRect();
  const v = state.view;
  // view.scale is CSS px per image px, already including the pinch zoom, and the offsets
  // are CSS px. So: undo rotation about the canvas centre, then translate, then scale.
  const sx = clientX - rect.left - rect.width / 2;
  const sy = clientY - rect.top - rect.height / 2;
  const r = -state.transform.rotation;
  const cos = Math.cos(r);
  const sin = Math.sin(r);
  const rx = sx * cos - sy * sin;
  const ry = sx * sin + sy * cos;
  return {
    x: (rx + rect.width / 2 - v.offsetX) / v.scale,
    y: (ry + rect.height / 2 - v.offsetY) / v.scale,
  };
}

function paintImage(ctx, canvas) {
  if (!state.image) return;
  const { scale, offsetX, offsetY, dpr } = state.view;
  const rect = canvas.getBoundingClientRect();
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  ctx.fillStyle = '#000';
  ctx.fillRect(0, 0, rect.width, rect.height);

  // translate → scale → rotate, as ZoomableImageV2 composes it, about the canvas centre.
  ctx.save();
  ctx.translate(rect.width / 2, rect.height / 2);
  ctx.rotate(state.transform.rotation);
  ctx.translate(-rect.width / 2, -rect.height / 2);
  ctx.drawImage(state.image, offsetX, offsetY, state.image.width * scale, state.image.height * scale);
  ctx.restore();
}

// ---------------------------------------------------------------- calibration

function paintCalibrate() {
  const canvas = $('cal-canvas');
  if (!state.image) return;
  layoutCanvas(canvas);
  const ctx = canvas.getContext('2d');
  paintImage(ctx, canvas);

  if (state.coinCircle) {
    const c = toCanvas({ x: state.coinCircle.cx, y: state.coinCircle.cy });
    ctx.setTransform(state.view.dpr, 0, 0, state.view.dpr, 0, 0);
    ctx.beginPath();
    ctx.arc(c.x, c.y, state.coinCircle.r * state.view.scale, 0, Math.PI * 2);
    ctx.strokeStyle = '#34c759';
    ctx.lineWidth = 2.5;
    ctx.stroke();
  }
}

function fitCoinAt(point) {
  const img = state.image;
  const full = document.createElement('canvas');
  full.width = img.width;
  full.height = img.height;
  const ctx = full.getContext('2d', { willReadFrequently: true });
  ctx.drawImage(img, 0, 0);
  const { data } = ctx.getImageData(0, 0, img.width, img.height);

  const r = JSON.parse(fit_coin_json(new Uint8Array(data.buffer), img.width, img.height, point.x, point.y));
  if (!r.ok) {
    state.coinCircle = null;
    $('cal-status').textContent = 'No edge there — tap the coin';
    $('cal-status').className = 'cal-status failed';
    paintCalibrate();
    return;
  }
  state.coinCircle = { cx: r.cx, cy: r.cy, r: r.r };
  state.pxPerMm = (r.r * 2) / state.coin.diameter;
  $('cal-status').textContent = `${state.pxPerMm.toFixed(3)} px/mm · tap to redo`;
  $('cal-status').className = 'cal-status found';
  buzz('success');
  paintCalibrate();
}

function setCoin(def) {
  state.coin = def;
  $('cal-coin-name').textContent = def.name;
  $('cal-coin-dia').textContent = `${def.diameter} mm`;
  if (state.coinCircle) {
    state.pxPerMm = (state.coinCircle.r * 2) / def.diameter;
    $('cal-status').textContent = `${state.pxPerMm.toFixed(3)} px/mm`;
    $('cal-status').className = 'cal-status found';
  }
}

// ---------------------------------------------------------------- measure

function paintMeasure() {
  const canvas = $('measure-canvas');
  if (!state.image) return;
  layoutCanvas(canvas);
  const ctx = canvas.getContext('2d');
  const dpr = state.view.dpr;
  paintImage(ctx, canvas);
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);

  if (state.coinCircle) {
    const c = toCanvas({ x: state.coinCircle.cx, y: state.coinCircle.cy });
    ctx.beginPath();
    ctx.arc(c.x, c.y, state.coinCircle.r * state.view.scale, 0, Math.PI * 2);
    ctx.strokeStyle = 'rgba(245, 184, 0, 0.5)';
    ctx.lineWidth = 2;
    ctx.stroke();
  }

  for (const m of state.measurements) drawMeasurement(ctx, m);

  const tint = MODE_TINT[state.mode] ?? MODE_TINT.distance;
  const pts = state.points.map(toCanvas);
  if (pts.length) {
    ctx.strokeStyle = tint.main;
    ctx.lineWidth = 2.5;
    ctx.beginPath();
    ctx.moveTo(pts[0].x, pts[0].y);
    for (const p of pts.slice(1)) ctx.lineTo(p.x, p.y);
    if (state.cursor && ['distance', 'angle', 'rectangle'].includes(state.mode)) {
      const c = toCanvas(state.cursor);
      ctx.lineTo(c.x, c.y);
      if (state.mode === 'rectangle') ctx.lineTo(pts[0].x, c.y);
    }
    ctx.stroke();
    for (const p of pts) dot(ctx, p, tint.main);
  }

  // A snap guide, as the app draws when the cursor locks to an axis.
  if (state.snapped && state.points.length && state.cursor) {
    const first = toCanvas(state.points[0]);
    const c = toCanvas(state.cursor);
    ctx.save();
    ctx.strokeStyle = 'rgba(255,255,255,0.35)';
    ctx.setLineDash([5, 5]);
    ctx.beginPath();
    ctx.moveTo(first.x, first.y);
    ctx.lineTo(c.x, c.y);
    ctx.stroke();
    ctx.restore();
  }
}

function dot(ctx, p, color) {
  ctx.beginPath();
  ctx.arc(p.x, p.y, 5, 0, Math.PI * 2);
  ctx.fillStyle = color;
  ctx.fill();
  ctx.strokeStyle = '#fff';
  ctx.lineWidth = 1.5;
  ctx.stroke();
}

function drawMeasurement(ctx, m) {
  const color = m.reading?.color?.main ?? MODE_TINT[m.mode]?.main ?? '#3B82F6';
  const pts = m.points.map(toCanvas);
  if (!pts.length) return;
  ctx.strokeStyle = color;
  ctx.lineWidth = 2.5;

  if (m.mode === 'circle') {
    const r = Math.hypot(pts[1].x - pts[0].x, pts[1].y - pts[0].y);
    ctx.beginPath();
    ctx.arc(pts[0].x, pts[0].y, r, 0, Math.PI * 2);
    ctx.stroke();
    dot(ctx, pts[0], color);
    return;
  }

  // A box is stored as two opposite corners; draw all four so it reads as a rectangle.
  let outline = pts;
  if (m.mode === 'rectangle' && pts.length >= 2) {
    const [a, b] = pts;
    outline = [a, { x: b.x, y: a.y }, b, { x: a.x, y: b.y }];
  }

  ctx.beginPath();
  ctx.moveTo(outline[0].x, outline[0].y);
  for (const p of outline.slice(1)) ctx.lineTo(p.x, p.y);
  if (m.closed || m.mode === 'rectangle') {
    ctx.closePath();
    ctx.fillStyle = `${color}22`;
    ctx.fill();
  }
  ctx.stroke();
  if (m.mode !== 'freehand' || m.points.length <= 8) for (const p of outline) dot(ctx, p, color);
}

function refreshReadings() {
  const labels = $('labels');
  labels.innerHTML = '';
  if (!state.measurements.length) return;

  const depths = JSON.stringify(state.measurements.map((m) => m.depth ?? null));
  const result = JSON.parse(read_session_json(sessionJson(), depths, state.unitSystem));
  if (!result.ok) return;

  result.readings.forEach((reading, i) => {
    const m = state.measurements[i];
    if (!m) return;
    m.reading = reading;
    const anchor = anchorFor(m);
    if (!anchor) return;
    const p = toCanvas(anchor);

    const el = document.createElement('div');
    el.className = 'label';
    el.textContent = m.label ? `${m.label}\n${reading.text}` : reading.text;
    if (reading.volume) el.textContent += `\n${reading.volume}`;
    el.style.left = `${p.x}px`;
    el.style.top = `${p.y}px`;
    el.style.color = reading.color?.main ?? '#fff';

    labels.append(el);
  });
}

/** The measurement point under a screen position, if any. */
function hitPoint(clientX, clientY) {
  const canvas = $('measure-canvas');
  const rect = canvas.getBoundingClientRect();
  const x = clientX - rect.left;
  const y = clientY - rect.top;
  for (let i = state.measurements.length - 1; i >= 0; i--) {
    const m = state.measurements[i];
    for (let j = 0; j < m.points.length; j++) {
      const c = toCanvas(m.points[j]);
      if (Math.hypot(c.x - x, c.y - y) < 18) return { measurement: i, point: j };
    }
  }
  return null;
}

/** The measurement whose badge is under a screen point, if any. */
function hitLabel(clientX, clientY) {
  const canvas = $('measure-canvas');
  const rect = canvas.getBoundingClientRect();
  const x = clientX - rect.left;
  const y = clientY - rect.top;
  for (let i = state.measurements.length - 1; i >= 0; i--) {
    const anchor = anchorFor(state.measurements[i]);
    if (!anchor) continue;
    const c = toCanvas(anchor);
    if (Math.hypot(c.x - x, c.y - y) < 26) return i;
  }
  return null;
}

function anchorFor(m) {
  const pts = m.points;
  if (!pts.length) return null;
  if (m.mode === 'circle') return pts[0];
  if (m.mode === 'freehand' || m.mode === 'polygon') {
    const sum = pts.reduce((a, p) => ({ x: a.x + p.x, y: a.y + p.y }), { x: 0, y: 0 });
    return { x: sum.x / pts.length, y: sum.y / pts.length };
  }
  const a = pts[0];
  const b = pts[1] ?? a;
  return { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 };
}

function sessionJson() {
  return JSON.stringify({
    image_width: state.image?.width ?? 1,
    image_height: state.image?.height ?? 1,
    calibration: { pixels_per_unit: state.pxPerMm || 1, unit: 'mm', calibration_type: 'coin' },
    coin_circle: state.coinCircle && state.coin
      ? {
          center_x: state.coinCircle.cx,
          center_y: state.coinCircle.cy,
          radius: state.coinCircle.r,
          coin_name: state.coin.name,
          coin_diameter_mm: state.coin.diameter,
        }
      : null,
    measurements: state.measurements.map((m, i) => ({
      id: m.id ?? String(i),
      mode: m.mode,
      is_closed: m.closed ?? !['distance', 'angle'].includes(m.mode),
      label: m.label ?? null,
      points: m.points,
    })),
    label: 'PanHandler',
  });
}

// ---------------------------------------------------------------- interaction

/**
 * Pinch, pan and rotate on a canvas, mirroring ZoomableImageV2:
 * one finger pans (calibration only), two fingers pinch and rotate, scale clamps 1–35.
 */
function attachGestures(canvas, { onTap, singleFingerPan = false, redraw }) {
  const points = new Map();
  let gesture = null;

  const distance = (a, b) => Math.hypot(b.x - a.x, b.y - a.y);
  const angle = (a, b) => Math.atan2(b.y - a.y, b.x - a.x);

  const beginPinch = () => {
    const [a, b] = [...points.values()];
    gesture = {
      kind: 'pinch',
      distance: distance(a, b),
      angle: angle(a, b),
      scale: state.transform.scale,
      rotation: state.transform.rotation,
    };
  };

  canvas.addEventListener('pointerdown', (event) => {
    points.set(event.pointerId, { x: event.clientX, y: event.clientY });
    canvas.style.touchAction = 'none';

    if (points.size === 2) {
      // The second finger turns whatever was happening into a pinch, and any pan it had
      // already applied stays applied.
      beginPinch();
    } else if (points.size === 1) {
      gesture = {
        kind: singleFingerPan ? 'pan' : 'tap',
        startX: event.clientX,
        startY: event.clientY,
        tx: state.transform.translateX,
        ty: state.transform.translateY,
        moved: 0,
      };
    } else {
      // A third finger: ignore it, but keep the pinch anchored on the first two.
      points.delete(event.pointerId);
    }
  });

  canvas.addEventListener('pointermove', (event) => {
    if (!points.has(event.pointerId)) return;
    points.set(event.pointerId, { x: event.clientX, y: event.clientY });
    if (!gesture) return;

    if (gesture.kind === 'pinch') {
      if (points.size < 2) return;
      const [a, b] = [...points.values()];
      state.transform.scale = Math.min(35, Math.max(1, gesture.scale * (distance(a, b) / gesture.distance)));
      state.transform.rotation = gesture.rotation + (angle(a, b) - gesture.angle);
      redraw();
      return;
    }

    if (gesture.kind === 'pan' || gesture.kind === 'tap') {
      // While a second finger may still be arriving, hold the pan back: a pinch moves
      // both fingers at once, and the first move must not be read as a pan.
      if (points.size === 1 && event.pointerType === 'touch' && gesture.moved === 0) {
        gesture.pending = { x: event.clientX, y: event.clientY };
        return;
      }
      const dx = event.clientX - gesture.startX;
      const dy = event.clientY - gesture.startY;
      gesture.moved = Math.hypot(dx, dy);
      if (gesture.kind === 'pan' || gesture.moved > 6) {
        state.transform.translateX = gesture.tx + dx;
        state.transform.translateY = gesture.ty + dy;
        redraw();
      }
    }
  });

  const finish = (event) => {
    const wasSingle = points.size === 1;
    points.delete(event.pointerId);

    // A short press is a tap even when the surface also pans: the app's calibration screen
    // both taps to fit the coin and drags to move the photo.
    const shortPress = gesture && gesture.moved < 6 && wasSingle && event.type === 'pointerup';
    if (shortPress && (gesture.kind === 'tap' || gesture.kind === 'pan')) {
      onTap?.(event.clientX, event.clientY);
    }

    if (points.size === 1) {
      // Dropping to one finger continues as a pan from where it is.
      const [remaining] = [...points.values()];
      gesture = {
        kind: 'pan',
        startX: remaining.x,
        startY: remaining.y,
        tx: state.transform.translateX,
        ty: state.transform.translateY,
        moved: 0,
      };
    } else {
      gesture = null;
    }
    redraw();
  };
  canvas.addEventListener('pointerup', finish);
  canvas.addEventListener('pointercancel', finish);

  canvas.addEventListener('wheel', (event) => {
    event.preventDefault();
    const factor = event.deltaY < 0 ? 1.12 : 0.9;
    state.transform.scale = Math.min(35, Math.max(1, state.transform.scale * factor));
    redraw();
  }, { passive: false });
}

function beginMeasureCanvas() {
  const canvas = $('measure-canvas');

  // Measure screen: a tap places a point (or drags a shape), two fingers pinch/pan/rotate.
  attachGestures(canvas, {
    redraw: paintMeasure,
    onTap: (cx, cy) => {
      if (!state.image) return;
      const p = toImage(cx, cy, canvas);

      // A tap on a measurement's badge edits it, rather than starting a new point there.
      const hit = hitLabel(cx, cy);
      if (hit !== null && !state.points.length) {
        openLabel(hit);
        return;
      }

      // circle / rectangle: first tap sets the corner, second completes it.
      if (state.mode === 'circle' || state.mode === 'rectangle') {
        if (!state.points.length) {
          state.points = [p];
          paintMeasure();
        } else {
          state.points = [state.points[0], p];
          if (Math.hypot(p.x - state.points[0].x, p.y - state.points[0].y) > 3) completeMeasurement();
          else state.points = [];
        }
        return;
      }

      // distance / angle: discrete taps, with alignment snap on the second point.
      let point = p;
      if (state.points.length === 1) {
        const s = JSON.parse(snap_json(state.points[0].x, state.points[0].y, p.x, p.y));
        if (s.snapped) point = { x: s.x, y: s.y };
      }
      state.points.push(point);
      if (state.points.length >= NEEDED[state.mode]) completeMeasurement();
      else paintMeasure();
    },
  });

  // Dragging an existing point edits the measurement, as the app's edit mode does.
  let moving = null;
  canvas.addEventListener('pointerdown', (event) => {
    if (!state.image || event.isPrimary === false) return;
    const hit = hitPoint(event.clientX, event.clientY);
    if (!hit) return;
    moving = hit;
    event.stopPropagation();
  }, { capture: true });
  canvas.addEventListener('pointermove', (event) => {
    if (!moving) return;
    const m = state.measurements[moving.measurement];
    if (!m) { moving = null; return; }
    m.points[moving.point] = toImage(event.clientX, event.clientY, canvas);
    refreshReadings();
    paintMeasure();
  }, { capture: true });
  canvas.addEventListener('pointerup', () => {
    if (!moving) return;
    moving = null;
    buzz('success');
    refreshReadings();
  }, { capture: true });

  // Freehand is a drag, so it keeps its own pointer tracking on top of the gesture layer.
  let tracing = false;
  canvas.addEventListener('pointerdown', (event) => {
    state.pointers.set(event.pointerId, { x: event.clientX, y: event.clientY });
    if (!state.image || state.mode !== 'freehand' || event.isPrimary === false) return;
    if (state.pointers.size > 1) return;
    tracing = true;
    state.points = [toImage(event.clientX, event.clientY, canvas)];
  });
  canvas.addEventListener('pointermove', (event) => {
    if (!tracing) return;
    state.points.push(toImage(event.clientX, event.clientY, canvas));
    paintMeasure();
  });
  canvas.addEventListener('pointerup', (event) => {
    state.pointers.delete(event.pointerId);
    if (!tracing) return;
    tracing = false;
    if (state.points.length > 2) completeMeasurement(true);
    else state.points = [];
    paintMeasure();
  });
}

function completeMeasurement(closed = true) {
  if (!state.points.length) return;
  const m = {
    id: `${Date.now()}`,
    mode: state.mode,
    points: state.points.slice(),
    closed: state.mode === 'freehand' ? closed : !['distance', 'angle'].includes(state.mode),
    reading: null,
  };
  state.measurements.push(m);
  state.points = [];
  state.cursor = null;
  state.snapped = false;

  // Four connected distance lines that close become one polygon, as in the app.
  if (m.mode === 'distance') mergePolygon(m.id);

  buzz('success');
  refreshReadings();
  paintMeasure();
}

function mergePolygon(lastId) {
  const segments = state.measurements
    .filter((m) => m.mode === 'distance')
    .map((m) => ({ id: m.id, a: [m.points[0].x, m.points[0].y], b: [m.points[1].x, m.points[1].y] }));
  if (segments.length < 3) return;

  const r = JSON.parse(detect_polygon_json(JSON.stringify(segments), lastId));
  if (!r.ok || !r.polygon) return;

  const used = new Set(r.polygon.segments);
  const points = r.polygon.points.map((p) => ({ x: p.x, y: p.y }));
  state.measurements = state.measurements.filter((m) => !used.has(m.id));
  state.measurements.push({
    id: `poly-${Date.now()}`,
    mode: 'polygon',
    points,
    closed: true,
    reading: null,
  });
}

function undo() {
  if (state.points.length) state.points = [];
  else state.measurements.pop();
  refreshReadings();
  paintMeasure();
}

function clearAll() {
  state.measurements = [];
  state.points = [];
  refreshReadings();
  paintMeasure();
}

// ---------------------------------------------------------------- label sheet

function openLabel(index) {
  const m = state.measurements[index];
  if (!m) return;
  state.labelTarget = index;
  $('label-input').value = m.label ?? '';
  $('depth-input').value = m.depth ? String(m.depth) : '';
  openSheet('sheet-label');
}

function saveLabel() {
  const m = state.measurements[state.labelTarget];
  if (!m) return;
  const name = $('label-input').value.trim();
  m.label = name || null;
  const depth = Number.parseFloat($('depth-input').value);
  m.depth = Number.isFinite(depth) && depth > 0 ? depth : undefined;
  closeSheet('sheet-label');
  refreshReadings();
}

function deleteMeasurement() {
  if (state.labelTarget === null) return;
  state.measurements.splice(state.labelTarget, 1);
  closeSheet('sheet-label');
  refreshReadings();
  paintMeasure();
}

// ---------------------------------------------------------------- coins

function renderCoinList(query = '') {
  const list = $('coin-list');
  const q = query.trim().toLowerCase();
  list.innerHTML = '';
  let shown = 0;

  for (const cat of state.coins) {
    const coins = cat.coins.filter((c) =>
      !q || c.name.toLowerCase().includes(q) ||
      (c.nativeName ?? '').toLowerCase().includes(q) ||
      c.country.toLowerCase().includes(q));
    if (!coins.length) continue;

    const group = document.createElement('div');
    group.className = 'coin-group';
    group.textContent = cat.label;
    list.append(group);

    for (const coin of coins) {
      shown += 1;
      const row = document.createElement('button');
      row.className = 'coin-row';
      row.innerHTML = '<span class="name"></span><span class="dia"></span>';
      row.querySelector('.name').textContent = coin.name;
      row.querySelector('.dia').textContent = `${coin.diameter} mm`;
      row.addEventListener('click', () => {
        setCoin(coin);
        closeSheet('sheet-coin');
      });
      list.append(row);
    }
  }

  if (!shown) {
    const empty = document.createElement('p');
    empty.className = 'coin-empty';
    empty.textContent = 'No coins match that search.';
    list.append(empty);
  }
}

// ---------------------------------------------------------------- export

function showExport() {
  if (!state.image || !state.coinCircle || !state.measurements.length) {
    $('cal-status').textContent = 'Measure something first';
    return;
  }
  const result = JSON.parse(build_bundle_json(sessionJson(), 3, null, null));
  if (!result.ok) return;
  state.bundle = result;

  const b = result.bounds_mm;
  $('export-readout').innerHTML = '';
  for (const [label, value] of [
    ['Scale', `${result.mm_per_pixel.toFixed(4)} mm/px`],
    ['Size', `${(b.max_x - b.min_x).toFixed(2)} × ${(b.max_y - b.min_y).toFixed(2)} mm`],
    ['Curves', String(result.curves)],
    ['Coin', result.coin_mm ? `${result.coin_mm.name} · ${result.coin_mm.diameter_mm} mm` : 'none'],
  ]) {
    const div = document.createElement('div');
    div.innerHTML = '<span></span><strong></strong>';
    div.querySelector('span').textContent = label;
    div.querySelector('strong').textContent = value;
    $('export-readout').append(div);
  }
  $('export-command').textContent =
    `solidcraft-cli run ${result.name}.solidcraft.json --save ${result.name}.sc`;
  window.__phBundle = JSON.stringify(result);
  openSheet('sheet-export');
}

function download(filename, body, mime) {
  const url = URL.createObjectURL(new Blob([body], { type: mime }));
  const a = document.createElement('a');
  a.href = filename;
  a.download = filename;
  a.click();
  setTimeout(() => URL.revokeObjectURL(url), 4000);
}

// ---------------------------------------------------------------- wiring

function setMode(mode) {
  if (state.mode !== mode) buzz(mode);
  state.mode = mode;
  state.points = [];
  state.cursor = null;
  state.snapped = false;
  const tint = MODE_TINT[mode];
  for (const btn of document.querySelectorAll('.mode')) {
    const on = btn.dataset.mode === mode;
    btn.setAttribute('aria-selected', String(on));
    if (on) {
      btn.style.setProperty('--mode-color', tint.main);
      btn.style.setProperty('--mode-glow', tint.glow);
    }
  }
  paintMeasure();
}

function wire() {
  $('screen-quote').addEventListener('click', () => {
    show('screen-camera');
    startCamera();
  });

  const onFile = async (event) => {
    const file = event.target.files?.[0];
    if (!file) return;
    state.image = await loadImage(file);
    state.coinCircle = null;
    state.pxPerMm = 0;
    state.measurements = [];
    state.points = [];
    state.transform = { scale: 1, translateX: 0, translateY: 0, rotation: 0 };
    $('cal-status').textContent = "Match the coin's outer edge";
    $('cal-status').className = 'cal-status';
    $('cal-zoom').textContent = '1.00×';
    show('screen-calibrate');
    requestAnimationFrame(paintCalibrate);
  };
  $('photo-input').addEventListener('change', onFile);
  $('library-input').addEventListener('change', onFile);

  const calCanvas = $('cal-canvas');
  attachGestures(calCanvas, {
    singleFingerPan: true,
    redraw: () => {
      $('cal-zoom').textContent = `${state.transform.scale.toFixed(2)}×`;
      paintCalibrate();
    },
    onTap: (x, y) => {
      if (!state.image) return;
      const p = toImage(x, y, calCanvas);
      fitCoinAt(p);
    },
  });

  $('cal-back').addEventListener('click', () => show('screen-camera'));
  $('cal-coin-btn').addEventListener('click', () => {
    $('coin-search').value = '';
    renderCoinList();
    openSheet('sheet-coin');
  });
  $('cal-help').addEventListener('click', () => openSheet('sheet-help'));
  $('cal-map').addEventListener('click', () => openSheet('sheet-map'));
  $('map-close').addEventListener('click', () => closeSheet('sheet-map'));
  $('map-save').addEventListener('click', () => {
    const r = JSON.parse(verbal_scale_json(
      Number($('map-screen').value) || 1,
      $('map-screen-unit').value,
      Number($('map-real').value) || 1,
      $('map-real-unit').value,
      state.image?.width ?? 780,
    ));
    if (!r.ok || !(r.pixels_per_mm > 0)) return;
    state.pxPerMm = r.pixels_per_mm;
    state.mapScale = { realUnit: $('map-real-unit').value };
    state.coinCircle = null;
    $('cal-chip-text').textContent = `Map • ${$('map-real').value}${$('map-real-unit').value}`;
    closeSheet('sheet-map');
    show('screen-measure');
    requestAnimationFrame(() => { paintMeasure(); refreshReadings(); });
  });
  $('cal-lock').addEventListener('click', () => {
    if (!state.coinCircle && !state.mapScale) {
      $('cal-status').textContent = 'Tap the coin first';
      $('cal-status').className = 'cal-status failed';
      return;
    }
    $('cal-chip-text').textContent = `${state.coin.name} • ${state.coin.diameter}mm`;
    buzz('lockin');
    show('screen-measure');
    requestAnimationFrame(() => { paintMeasure(); refreshReadings(); });
  });

  beginMeasureCanvas();
  for (const btn of document.querySelectorAll('.mode')) {
    btn.addEventListener('click', () => setMode(btn.dataset.mode));
  }
  // Swipe the tool row to cycle, as the app's mode swipe does.
  const row = $('mode-row');
  let startX = null;
  row.addEventListener('touchstart', (e) => { startX = e.touches[0].clientX; }, { passive: true });
  row.addEventListener('touchend', (e) => {
    if (startX === null) return;
    const dx = e.changedTouches[0].clientX - startX;
    startX = null;
    if (Math.abs(dx) < 45) return;
    const i = MODES.indexOf(state.mode);
    setMode(MODES[(i + (dx < 0 ? 1 : MODES.length - 1)) % MODES.length]);
  });

  $('measure-back').addEventListener('click', () => show('screen-camera'));
  $('measure-help').addEventListener('click', () => openSheet('sheet-help'));
  $('act-measure').addEventListener('click', () => { state.points = []; paintMeasure(); });
  $('act-undo').addEventListener('click', undo);
  $('act-clear').addEventListener('click', clearAll);
  $('act-share').addEventListener('click', shareImage);
  $('act-cad').addEventListener('click', showExport);

  $('cam-help').addEventListener('click', () => openSheet('sheet-help'));
  $('cam-coin').addEventListener('click', () => openSheet('sheet-photo-type'));
  $('phototype-close').addEventListener('click', () => closeSheet('sheet-photo-type'));
  for (const row of document.querySelectorAll('.type-row')) {
    row.addEventListener('click', () => {
      closeSheet('sheet-photo-type');
      if (row.dataset.type === 'coin') { renderCoinList(); openSheet('sheet-coin'); }
      else openSheet('sheet-map');
    });
  }

  $('coin-close').addEventListener('click', () => closeSheet('sheet-coin'));
  $('coin-search').addEventListener('input', (e) => renderCoinList(e.target.value));
  $('help-close').addEventListener('click', () => closeSheet('sheet-help'));
  $('export-close').addEventListener('click', () => closeSheet('sheet-export'));
  $('label-close').addEventListener('click', () => closeSheet('sheet-label'));
  $('label-save').addEventListener('click', saveLabel);
  $('label-delete').addEventListener('click', deleteMeasurement);

  $('dl-dxf').addEventListener('click', () => state.bundle && download(`${state.bundle.name}.dxf`, state.bundle.dxf, 'application/dxf'));
  $('dl-script').addEventListener('click', () => state.bundle && download(`${state.bundle.name}.solidcraft.json`, state.bundle.script, 'application/json'));
  $('dl-svg').addEventListener('click', () => state.bundle && download(`${state.bundle.name}-trace.svg`, state.bundle.svg, 'image/svg+xml'));

  for (const sheet of document.querySelectorAll('.sheet')) {
    sheet.addEventListener('click', (e) => { if (e.target === sheet) sheet.classList.remove('open'); });
  }

  window.addEventListener('resize', () => {
    if ($('screen-calibrate').classList.contains('active')) paintCalibrate();
    if ($('screen-measure').classList.contains('active')) { paintMeasure(); refreshReadings(); }
  });

  // ---------------------------------------------------------------- live camera
  //
  // The app shows a live preview and auto-captures when the phone is square-on and still.
  // getUserMedia gives the same thing in the browser; the frame is grabbed to a canvas so
  // the rest of the flow (calibration, measuring) works identically.
  const video = $('camera-video');

  const startCamera = async () => {
    if (state.stream || !navigator.mediaDevices?.getUserMedia) return;
    try {
      state.stream = await navigator.mediaDevices.getUserMedia({
        video: { facingMode: { ideal: 'environment' }, width: { ideal: 3024 } },
        audio: false,
      });
      video.srcObject = state.stream;
      video.hidden = false;
      await video.play().catch(() => {});
    } catch {
      // No camera (or refused): the file pickers still work, which is the desktop path.
      video.hidden = true;
    }
  };

  /** Grabs the current video frame as a photo, the way the shutter does. */
  const grabFrame = async () => {
    if (!state.stream || !video.videoWidth) return null;
    const canvas = document.createElement('canvas');
    canvas.width = video.videoWidth;
    canvas.height = video.videoHeight;
    canvas.getContext('2d').drawImage(video, 0, 0);
    const blob = await new Promise((r) => canvas.toBlob(r, 'image/jpeg', 0.95));
    if (!blob) return null;
    return loadImage(new File([blob], 'capture.jpg', { type: 'image/jpeg' }));
  };

  const beginCalibration = (img) => {
    state.image = img;
    state.coinCircle = null;
    state.pxPerMm = 0;
    state.measurements = [];
    state.points = [];
    state.transform = { scale: 1, translateX: 0, translateY: 0, rotation: 0 };
    $('cal-status').textContent = "Match the coin's outer edge";
    $('cal-status').className = 'cal-status';
    $('cal-zoom').textContent = '1.00×';
    show('screen-calibrate');
    requestAnimationFrame(paintCalibrate);
  };

  $('shutter').addEventListener('click', async () => {
    const frame = await grabFrame();
    if (frame) beginCalibration(frame);
  });

  // The level: device tilt drives the bubble through the same maths as the app.
  const bubble = $('bubble');
  const guidanceEl = $('guidance');
  const applyLevel = (beta, gamma) => {
    const l = JSON.parse(level_json(beta, gamma));
    state.recentTilts.push(l.tilt_degrees);
    if (state.recentTilts.length > 10) state.recentTilts.shift();
    updateAutoCapture(beta, gamma);
    bubble.style.transform = `translate(${l.bubble_x}px, ${l.bubble_y}px)`;
    bubble.style.boxShadow = `0 0 ${8 + l.glow * 22}px var(--bubble-glow)`;
    if (l.guidance) {
      guidanceEl.textContent = l.guidance;
      guidanceEl.classList.add('show');
    } else if (l.tilt_degrees < 2) {
      guidanceEl.textContent = 'Level';
      guidanceEl.classList.add('show');
    } else {
      guidanceEl.classList.remove('show');
    }
  };

  const updateAutoCapture = (beta, gamma) => {
    const r = JSON.parse(capture_json(
      beta, gamma,
      JSON.stringify(state.recentTilts),
      JSON.stringify(state.recentAccel),
    ));
    const badge = $('auto-badge');
    if (badge) badge.hidden = !(r.auto_capture || r.alignment === 'good');
    if (r.auto_capture && state.holdingShutter) {
      state.holdingShutter = false;
      grabFrame().then((f) => f && beginCalibration(f));
    }
  };

  // The listener is attached straight away: on desktop and Android orientation events
  // need no permission, and on iOS the prompt is raised on the first tap below.
  window.addEventListener('deviceorientation', (e) => {
    if (e.beta == null || e.gamma == null) return;
    applyLevel(e.beta, e.gamma);
  }, { passive: true });

  // iOS 13+ gates the sensor behind a gesture-driven prompt.
  const askMotion = async () => {
    try {
      if (typeof DeviceOrientationEvent?.requestPermission === 'function') {
        await DeviceOrientationEvent.requestPermission();
      }
    } catch { /* refused: the drag fallback below still works */ }
  };
  $('screen-camera').addEventListener('pointerdown', askMotion, { once: true });

  // No sensor (desktop, or permission refused): drag the bubble to square up by hand.
  let draggingLevel = false;
  const track = document.querySelector('.bubble-track');
  const fromPointer = (clientX, clientY) => {
    const r = track.getBoundingClientRect();
    const dx = Math.max(-1, Math.min(1, (clientX - (r.left + r.width / 2)) / (r.width / 2)));
    const dy = Math.max(-1, Math.min(1, (clientY - (r.top + r.height / 2)) / (r.height / 2)));
    // Feed the engine a tilt that would put the bubble there, so one code path decides.
    applyLevel(-dy * 15, -dx * 15);
  };
  track.addEventListener('pointerdown', (e) => {
    draggingLevel = true;
    track.setPointerCapture(e.pointerId);
    fromPointer(e.clientX, e.clientY);
  });
  track.addEventListener('pointermove', (e) => {
    if (draggingLevel) fromPointer(e.clientX, e.clientY);
  });
  track.addEventListener('pointerup', (e) => {
    draggingLevel = false;
    track.releasePointerCapture?.(e.pointerId);
  });
}

async function shareImage() {
  const canvas = $('measure-canvas');
  const blob = await new Promise((r) => canvas.toBlob(r, 'image/jpeg', 0.92));
  if (!blob) return;
  const file = new File([blob], 'PanHandler.jpg', { type: 'image/jpeg' });
  if (navigator.canShare?.({ files: [file] })) {
    await navigator.share({ files: [file], title: 'PanHandler measurements' });
  } else {
    download('PanHandler.jpg', blob, 'image/jpeg');
  }
}

// ---------------------------------------------------------------- boot

async function main() {
  await init(new URL('./wasm/panhandler_bg.wasm?v=BUILD', import.meta.url));

  const [coins, quotes] = await Promise.all([
    fetch('./coins.json').then((r) => r.json()),
    fetch('./quotes.json').then((r) => r.json()),
  ]);
  state.coins = coins;
  state.quotes = quotes;

  applyTheme(Math.floor(Math.random() * 7));

  const quarter = coins.flatMap((c) => c.coins).find((c) => c.name === 'Quarter' && c.currency === 'USD');
  setCoin(quarter ?? coins[0].coins[0]);

  const q = quotes[Math.floor(Math.random() * quotes.length)];
  $('quote-text').textContent = `“${q.text}”`;
  $('quote-author').textContent = q.year ? `— ${q.author}, ${q.year}` : `— ${q.author}`;

  wire();
  setMode('rectangle');
  show('screen-quote');

  window.__ph = state;
  const wanted = new URLSearchParams(location.search).get('screen');
  if (wanted) show(`screen-${wanted}`);
}

main().catch((err) => {
  console.error(err);
  document.body.innerHTML = `<pre style="padding:24px;color:#ff9f0a">${err.message}</pre>`;
});
