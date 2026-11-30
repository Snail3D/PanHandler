// PanHandler for the web — the iOS app's flow and look.
//   quote → camera → calibrate (match the coin) → measure → share / SolidCraft
//
// Geometry, formatting, snapping, polygon detection and the SolidCraft bundle all come from
// the Rust core in WebAssembly. This file is the screen plumbing.

import init, {
  build_bundle_json,
  detect_polygon_json,
  fit_coin_json,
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
  zoom: 1,
  pan: { x: 0, y: 0 },
  view: { scale: 1, offsetX: 0, offsetY: 0, dpr: 1 },
  labelTarget: null,
  bundle: null,
};

// ---------------------------------------------------------------- screens

function show(id) {
  for (const s of document.querySelectorAll('.screen')) s.classList.toggle('active', s.id === id);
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
  const scale = contain * state.zoom;
  state.view = {
    scale,
    offsetX: (rect.width - img.width * scale) / 2 + state.pan.x,
    offsetY: (rect.height - img.height * scale) / 2 + state.pan.y,
    dpr,
  };
}

const toCanvas = (p) => ({
  x: state.view.offsetX + p.x * state.view.scale,
  y: state.view.offsetY + p.y * state.view.scale,
});

function toImage(clientX, clientY, canvas) {
  const rect = canvas.getBoundingClientRect();
  return {
    x: (clientX - rect.left - state.view.offsetX) / state.view.scale,
    y: (clientY - rect.top - state.view.offsetY) / state.view.scale,
  };
}

function paintImage(ctx, canvas) {
  if (!state.image) return;
  const { scale, offsetX, offsetY, dpr } = state.view;
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  ctx.fillStyle = '#000';
  ctx.fillRect(0, 0, canvas.width, canvas.height);
  ctx.drawImage(state.image, offsetX, offsetY, state.image.width * scale, state.image.height * scale);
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

function beginMeasureCanvas() {
  const canvas = $('measure-canvas');

  canvas.addEventListener('pointerdown', (event) => {
    if (!state.image) return;
    canvas.setPointerCapture(event.pointerId);
    const p = toImage(event.clientX, event.clientY, canvas);

    // Tap a measurement's badge to edit it, rather than starting a new point there.
    const hit = hitLabel(event.clientX, event.clientY);
    if (hit !== null && !state.points.length) {
      openLabel(hit);
      return;
    }

    if (['circle', 'rectangle', 'freehand'].includes(state.mode)) {
      state.dragging = true;
      state.dragStart = p;
      state.points = [p];
      return;
    }

    // distance / angle: discrete taps, with alignment snap on the second point
    let point = p;
    if (state.points.length === 1) {
      const s = JSON.parse(snap_json(state.points[0].x, state.points[0].y, p.x, p.y));
      if (s.snapped) point = { x: s.x, y: s.y };
    }
    state.points.push(point);
    if (state.points.length >= NEEDED[state.mode]) completeMeasurement();
    else paintMeasure();
  });

  canvas.addEventListener('pointermove', (event) => {
    if (!state.image) return;
    const p = toImage(event.clientX, event.clientY, canvas);

    if (state.dragging) {
      if (state.mode === 'freehand') state.points.push(p);
      else state.points = [state.dragStart, p];
      paintMeasure();
      return;
    }

    if (state.points.length === 1) {
      const s = JSON.parse(snap_json(state.points[0].x, state.points[0].y, p.x, p.y));
      state.snapped = s.snapped;
      state.cursor = s.snapped ? { x: s.x, y: s.y } : p;
      paintMeasure();
    }
  });

  canvas.addEventListener('pointerup', (event) => {
    if (!state.dragging) return;
    state.dragging = false;
    const p = toImage(event.clientX, event.clientY, canvas);

    if (state.mode === 'circle' || state.mode === 'rectangle') {
      state.points = [state.dragStart, p];
      if (Math.hypot(p.x - state.dragStart.x, p.y - state.dragStart.y) > 3) completeMeasurement();
      else state.points = [];
    } else if (state.mode === 'freehand') {
      if (state.points.length > 2) completeMeasurement(true);
      else state.points = [];
    }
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
  $('screen-quote').addEventListener('click', () => show('screen-camera'));

  const onFile = async (event) => {
    const file = event.target.files?.[0];
    if (!file) return;
    state.image = await loadImage(file);
    state.coinCircle = null;
    state.pxPerMm = 0;
    state.measurements = [];
    state.points = [];
    state.zoom = 1;
    state.pan = { x: 0, y: 0 };
    $('cal-status').textContent = "Match the coin's outer edge";
    $('cal-status').className = 'cal-status';
    $('cal-zoom').textContent = '1.00×';
    show('screen-calibrate');
    requestAnimationFrame(paintCalibrate);
  };
  $('photo-input').addEventListener('change', onFile);
  $('library-input').addEventListener('change', onFile);

  const calCanvas = $('cal-canvas');
  calCanvas.addEventListener('pointerdown', (e) => {
    if (state.image) fitCoinAt(toImage(e.clientX, e.clientY, calCanvas));
  });
  // Pinch-free zoom: wheel and the two-finger gesture both scale the photo.
  calCanvas.addEventListener('wheel', (e) => {
    e.preventDefault();
    state.zoom = Math.min(6, Math.max(1, state.zoom * (e.deltaY < 0 ? 1.12 : 0.9)));
    $('cal-zoom').textContent = `${state.zoom.toFixed(2)}×`;
    paintCalibrate();
  }, { passive: false });

  $('cal-back').addEventListener('click', () => show('screen-camera'));
  $('cal-coin-btn').addEventListener('click', () => {
    $('coin-search').value = '';
    renderCoinList();
    openSheet('sheet-coin');
  });
  $('cal-help').addEventListener('click', () => openSheet('sheet-help'));
  $('cal-lock').addEventListener('click', () => {
    if (!state.coinCircle) {
      $('cal-status').textContent = 'Tap the coin first';
      $('cal-status').className = 'cal-status failed';
      return;
    }
    $('cal-chip-text').textContent = `${state.coin.name} • ${state.coin.diameter}mm`;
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
  $('cam-coin').addEventListener('click', () => { renderCoinList(); openSheet('sheet-coin'); });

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

  // The level bubble follows the pointer tilt on a device with motion sensors.
  if (window.DeviceOrientationEvent) {
    window.addEventListener('deviceorientation', (e) => {
      const bubble = $('bubble');
      const gamma = Math.max(-30, Math.min(30, e.gamma ?? 0));
      bubble.style.transform = `translateX(${(gamma / 30) * 55}px)`;
      const guidance = $('guidance');
      if (Math.abs(gamma) < 3) {
        guidance.textContent = 'Level';
        guidance.classList.add('show');
      } else {
        guidance.textContent = gamma > 0 ? 'Tilt left' : 'Tilt right';
        guidance.classList.add('show');
      }
    }, { passive: true });
  }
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
