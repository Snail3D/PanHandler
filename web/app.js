// PanHandler for the web — the same flow as the iOS app:
// quote → photo → calibrate (tap the coin) → measure → share / export to SolidCraft.
//
// Every number on screen comes from the Rust core compiled to WebAssembly: the coin fit, the
// measurement values, the formatting and the SolidCraft bundle. This file is canvas plumbing.

import init, {
  build_bundle_json,
  coin_by_name_json,
  fit_coin_json,
  read_session_json,
  version,
} from './wasm/panhandler.js?v=BUILD';

const $ = (id) => document.getElementById(id);

const MODES = ['distance', 'angle', 'circle', 'rectangle', 'freehand'];
const POINTS_NEEDED = { distance: 2, angle: 3, circle: 2, rectangle: 2, freehand: 0 };

const state = {
  image: null,
  coins: [],
  quotes: [],
  quote: null,
  coin: null,          // the selected coin definition
  coinCircle: null,    // { cx, cy, r } in original image pixels
  pxPerMm: 0,
  mode: 'distance',
  points: [],          // points of the measurement in progress, image pixels
  measurements: [],    // completed measurements
  dragging: false,
  dragStart: null,
  cursor: null,
  unitSystem: 'metric',
  bundle: null,
  zoom: 1,
  pan: { x: 0, y: 0 },
  // canvas mapping: image pixels → canvas CSS pixels
  view: { scale: 1, offsetX: 0, offsetY: 0 },
};

// ---------------------------------------------------------------- screens

function show(id) {
  for (const s of document.querySelectorAll('.screen')) s.classList.toggle('active', s.id === id);
}

function openSheet(id) { $(id).classList.add('open'); }
function closeSheet(id) { $(id).classList.remove('open'); }

// ---------------------------------------------------------------- quote

function pickQuote() {
  const list = state.quotes;
  if (!list.length) return { text: 'Measure twice.', author: 'Old workshop rule' };
  return list[Math.floor(Math.random() * list.length)];
}

function renderQuote() {
  state.quote = pickQuote();
  $('quote-text').textContent = `“${state.quote.text}”`;
  $('quote-author').textContent = state.quote.year
    ? `— ${state.quote.author}, ${state.quote.year}`
    : `— ${state.quote.author}`;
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

/** Fits the photo into its canvas (contain), and remembers the mapping. */
function layoutCanvas(canvas) {
  const img = state.image;
  if (!img) return;
  const rect = canvas.getBoundingClientRect();
  const dpr = Math.min(3, window.devicePixelRatio || 1);
  canvas.width = Math.round(rect.width * dpr);
  canvas.height = Math.round(rect.height * dpr);

  const contain = Math.min(rect.width / img.width, rect.height / img.height);
  const scale = contain * state.zoom;
  const drawW = img.width * scale;
  const drawH = img.height * scale;
  const offsetX = (rect.width - drawW) / 2 + state.pan.x;
  const offsetY = (rect.height - drawH) / 2 + state.pan.y;

  state.view = { scale, offsetX, offsetY, dpr };
}

const toCanvas = (p) => ({
  x: state.view.offsetX + p.x * state.view.scale,
  y: state.view.offsetY + p.y * state.view.scale,
});

const toImage = (clientX, clientY, canvas) => {
  const rect = canvas.getBoundingClientRect();
  return {
    x: (clientX - rect.left - state.view.offsetX) / state.view.scale,
    y: (clientY - rect.top - state.view.offsetY) / state.view.scale,
  };
};

function paintImage(ctx, canvas) {
  if (!state.image) return;
  const { scale, offsetX, offsetY, dpr } = state.view;
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  ctx.fillStyle = '#000';
  ctx.fillRect(0, 0, canvas.width, canvas.height);
  ctx.drawImage(state.image, offsetX, offsetY, state.image.width * scale, state.image.height * scale);
}

// ---------------------------------------------------------------- calibration screen

function paintCalibrate() {
  const canvas = $('cal-canvas');
  if (!state.image) return;
  layoutCanvas(canvas);
  const ctx = canvas.getContext('2d');
  paintImage(ctx, canvas);

  const dpr = state.view.dpr;
  if (state.coinCircle) {
    const c = toCanvas({ x: state.coinCircle.cx, y: state.coinCircle.cy });
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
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

  const result = JSON.parse(
    fit_coin_json(new Uint8Array(data.buffer), img.width, img.height, point.x, point.y),
  );

  if (!result.ok) {
    state.coinCircle = null;
    $('cal-status').textContent = 'No edge there — tap the coin centre';
    $('cal-status').className = 'fine status failed';
    paintCalibrate();
    return;
  }

  state.coinCircle = { cx: result.cx, cy: result.cy, r: result.r };
  state.pxPerMm = (result.r * 2) / state.coin.diameter;
  $('cal-status').textContent =
    `Coin found ⌀ ${(result.r * 2).toFixed(0)} px · ${state.pxPerMm.toFixed(3)} px/mm`;
  $('cal-status').className = 'fine status found';
  paintCalibrate();
}

function setCoin(def) {
  state.coin = def;
  $('cal-pick-coin').textContent = def.name;
  $('cal-coin-name').textContent = def.name;
  $('cal-coin-dia').textContent = `${def.diameter} mm`;
  // A new coin invalidates the fit: the radius is the same but the mm/px changes.
  if (state.coinCircle) {
    state.pxPerMm = (state.coinCircle.r * 2) / def.diameter;
    $('cal-status').textContent = `${state.pxPerMm.toFixed(3)} px/mm`;
    $('cal-status').className = 'fine status found';
  }
}

// ---------------------------------------------------------------- measurement screen

function paintMeasure() {
  const canvas = $('measure-canvas');
  if (!state.image) return;
  layoutCanvas(canvas);
  const ctx = canvas.getContext('2d');
  const dpr = state.view.dpr;
  paintImage(ctx, canvas);
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);

  // The coin, faint, as a reminder of the scale.
  if (state.coinCircle) {
    const c = toCanvas({ x: state.coinCircle.cx, y: state.coinCircle.cy });
    ctx.beginPath();
    ctx.arc(c.x, c.y, state.coinCircle.r * state.view.scale, 0, Math.PI * 2);
    ctx.strokeStyle = 'rgba(245, 184, 0, 0.55)';
    ctx.lineWidth = 2;
    ctx.stroke();
  }

  for (const m of state.measurements) {
    const color = m.reading?.color?.main ?? '#3B82F6';
    drawShape(ctx, m, color);
  }

  // The measurement in progress.
  const color = MODE_COLORS[state.mode] ?? '#3B82F6';
  const pts = state.points.map(toCanvas);
  if (pts.length) {
    ctx.strokeStyle = color;
    ctx.lineWidth = 2.5;
    ctx.beginPath();
    ctx.moveTo(pts[0].x, pts[0].y);
    for (const p of pts.slice(1)) ctx.lineTo(p.x, p.y);
    if (state.cursor && (state.mode === 'distance' || state.mode === 'angle' || state.mode === 'rectangle')) {
      const c = toCanvas(state.cursor);
      ctx.lineTo(c.x, c.y);
      if (state.mode === 'rectangle') ctx.lineTo(pts[0].x, c.y);
    }
    ctx.stroke();
    for (const p of pts) dot(ctx, p, color);
  }
}

const MODE_COLORS = {
  distance: '#3B82F6',
  angle: '#10B981',
  circle: '#EF4444',
  rectangle: '#DC2626',
  freehand: '#10B981',
};

function dot(ctx, p, color) {
  ctx.beginPath();
  ctx.arc(p.x, p.y, 5, 0, Math.PI * 2);
  ctx.fillStyle = color;
  ctx.fill();
  ctx.strokeStyle = '#fff';
  ctx.lineWidth = 1.5;
  ctx.stroke();
}

function drawShape(ctx, m, color) {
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

  if (m.mode === 'freehand' || m.mode === 'polygon') {
    ctx.beginPath();
    ctx.moveTo(pts[0].x, pts[0].y);
    for (const p of pts.slice(1)) ctx.lineTo(p.x, p.y);
    if (m.closed) {
      ctx.closePath();
      ctx.fillStyle = `${color}22`;
      ctx.fill();
    }
    ctx.stroke();
    return;
  }

  ctx.beginPath();
  ctx.moveTo(pts[0].x, pts[0].y);
  for (const p of pts.slice(1)) ctx.lineTo(p.x, p.y);
  if (m.mode === 'rectangle' && pts.length >= 2) {
    ctx.closePath();
    ctx.fillStyle = `${color}18`;
    ctx.fill();
  }
  ctx.stroke();
  for (const p of pts) dot(ctx, p, color);
}

/** Recomputes every reading through the Rust engine and re-renders the labels. */
function refreshReadings() {
  const labels = $('labels');
  labels.innerHTML = '';
  if (!state.measurements.length) return;

  const session = sessionJson({ includePartial: false });
  const depths = JSON.stringify(state.measurements.map((m) => m.depth ?? null));
  const result = JSON.parse(read_session_json(session, depths, state.unitSystem));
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
    const name = m.label ? `${m.label}\n` : '';
    el.textContent = `${name}${reading.text}`;
    el.style.whiteSpace = 'pre';
    el.style.left = `${p.x}px`;
    el.style.top = `${p.y}px`;
    el.style.color = reading.color?.main ?? '#fff';
    el.addEventListener('pointerdown', () => promptLabel(i));
    labels.append(el);
  });
}

/** The app's label modal: rename a measurement, and add a depth to get a volume. */
function promptLabel(index) {
  const m = state.measurements[index];
  if (!m) return;
  const current = m.label ?? '';
  const next = window.prompt('Label this measurement (leave blank to clear)', current);
  if (next === null) return;
  m.label = next.trim() || null;

  if (m.reading?.area) {
    const depth = window.prompt('Depth in mm for a volume? (blank to skip)', m.depth ? String(m.depth) : '');
    if (depth !== null) {
      const parsed = Number.parseFloat(depth);
      m.depth = Number.isFinite(parsed) && parsed > 0 ? parsed : undefined;
    }
  }
  refreshReadings();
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

function sessionJson({ includePartial = false } = {}) {
  const measurements = state.measurements.map((m, i) => ({
    id: m.id ?? String(i),
    mode: m.mode,
    is_closed: m.closed ?? m.mode !== 'distance',
    label: m.label ?? null,
    points: m.points,
  }));

  if (includePartial && state.points.length >= 2) {
    measurements.push({
      id: 'partial',
      mode: state.mode,
      is_closed: state.mode !== 'distance' && state.mode !== 'angle',
      points: state.points,
    });
  }

  return JSON.stringify({
    image_width: state.image?.width ?? 1,
    image_height: state.image?.height ?? 1,
    calibration: {
      pixels_per_unit: state.pxPerMm || 1,
      unit: 'mm',
      calibration_type: 'coin',
    },
    coin_circle: state.coinCircle && state.coin
      ? {
          center_x: state.coinCircle.cx,
          center_y: state.coinCircle.cy,
          radius: state.coinCircle.r,
          coin_name: state.coin.name,
          coin_diameter_mm: state.coin.diameter,
        }
      : null,
    measurements,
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

    if (state.mode === 'circle' || state.mode === 'rectangle') {
      state.dragging = true;
      state.dragStart = p;
      state.points = [p];
      return;
    }

    if (state.mode === 'freehand') {
      state.dragging = true;
      state.points = [p];
      return;
    }

    // distance / angle: discrete taps
    state.points.push(p);
    if (state.points.length >= POINTS_NEEDED[state.mode]) completeMeasurement();
    else paintMeasure();
  });

  canvas.addEventListener('pointermove', (event) => {
    if (!state.image) return;
    const p = toImage(event.clientX, event.clientY, canvas);

    if (state.dragging) {
      if (state.mode === 'freehand') {
        state.points.push(p);
      } else {
        state.points = [state.dragStart, p];
      }
      paintMeasure();
      return;
    }

    if (state.points.length) {
      state.cursor = p;
      paintMeasure();
    }
  });

  canvas.addEventListener('pointerup', (event) => {
    if (!state.dragging) return;
    state.dragging = false;
    const p = toImage(event.clientX, event.clientY, canvas);

    if (state.mode === 'circle' || state.mode === 'rectangle') {
      state.points = [state.dragStart, p];
      const moved = Math.hypot(p.x - state.dragStart.x, p.y - state.dragStart.y);
      if (moved > 3) completeMeasurement();
      else state.points = [];
    } else if (state.mode === 'freehand') {
      if (state.points.length > 2) completeMeasurement(true);
      else state.points = [];
    }
    paintMeasure();
  });
}

function completeMeasurement(closed = true) {
  const points = state.points.slice();
  if (!points.length) return;
  state.measurements.push({
    id: `${Date.now()}`,
    mode: state.mode,
    points,
    closed: state.mode === 'freehand' ? closed : state.mode !== 'distance' && state.mode !== 'angle',
    reading: null,
  });
  state.points = [];
  state.cursor = null;
  refreshReadings();
  paintMeasure();
  closeSheetIfAny();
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

function closeSheetIfAny() {
  for (const s of document.querySelectorAll('.sheet.open')) s.classList.remove('open');
}

// ---------------------------------------------------------------- coin picker

function renderCoinList(query = '') {
  const list = $('coin-list');
  const q = query.trim().toLowerCase();
  list.innerHTML = '';

  let shown = 0;
  for (const cat of state.coins) {
    const coins = cat.coins.filter((c) =>
      !q ||
      c.name.toLowerCase().includes(q) ||
      (c.nativeName ?? '').toLowerCase().includes(q) ||
      c.country.toLowerCase().includes(q) ||
      c.currency.toLowerCase().includes(q),
    );
    if (!coins.length) continue;

    const group = document.createElement('div');
    group.className = 'coin-group';
    group.textContent = cat.label;
    list.append(group);

    for (const coin of coins) {
      shown += 1;
      const row = document.createElement('button');
      row.className = 'coin-row';
      row.innerHTML = `<span class="name"></span><span class="dia"></span>`;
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

function buildBundle() {
  if (!state.image || !state.coinCircle || !state.measurements.length) return null;
  const result = JSON.parse(build_bundle_json(sessionJson(), 3, null, null));
  return result.ok ? result : null;
}

function showExport() {
  const bundle = buildBundle();
  if (!bundle) {
    alert('Measure something first.');
    return;
  }
  state.bundle = bundle;
  const b = bundle.bounds_mm;
  $('export-readout').innerHTML = '';
  for (const [label, value] of [
    ['Scale', `${bundle.mm_per_pixel.toFixed(4)} mm/px`],
    ['Size', `${(b.max_x - b.min_x).toFixed(2)} × ${(b.max_y - b.min_y).toFixed(2)} mm`],
    ['Curves', String(bundle.curves)],
    ['Coin', bundle.coin_mm ? `${bundle.coin_mm.name} · ${bundle.coin_mm.diameter_mm} mm` : 'none'],
  ]) {
    const div = document.createElement('div');
    div.innerHTML = `<span></span><strong></strong>`;
    div.querySelector('span').textContent = label;
    div.querySelector('strong').textContent = value;
    $('export-readout').append(div);
  }
  $('export-command').textContent =
    `solidcraft-cli run ${bundle.name}.solidcraft.json --save ${bundle.name}.sc`;
  for (const id of ['dl-dxf', 'dl-script', 'dl-svg']) $(id).disabled = false;
  window.__phBundle = JSON.stringify(bundle);
  openSheet('sheet-export');
}

function download(filename, body, mime) {
  const url = URL.createObjectURL(new Blob([body], { type: mime }));
  const a = document.createElement('a');
  a.href = url;
  a.download = filename;
  a.click();
  setTimeout(() => URL.revokeObjectURL(url), 4000);
}

// ---------------------------------------------------------------- wiring

function wire() {
  // Quote → photo
  $('screen-quote').addEventListener('click', () => show('screen-photo'));

  // Photo pickers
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
    $('cal-status').textContent = 'Tap the coin to find its edge';
    $('cal-status').className = 'fine status';
    show('screen-calibrate');
    requestAnimationFrame(paintCalibrate);
  };
  $('photo-input').addEventListener('change', onFile);
  $('library-input').addEventListener('change', onFile);

  // Calibration
  const calCanvas = $('cal-canvas');
  calCanvas.addEventListener('pointerdown', (event) => {
    if (!state.image) return;
    fitCoinAt(toImage(event.clientX, event.clientY, calCanvas));
  });
  $('cal-back').addEventListener('click', () => show('screen-photo'));
  $('cal-pick-coin').addEventListener('click', () => {
    $('coin-search').value = '';
    renderCoinList();
    openSheet('sheet-coin');
  });
  $('coin-close').addEventListener('click', () => closeSheet('sheet-coin'));
  $('coin-search').addEventListener('input', (e) => renderCoinList(e.target.value));
  $('cal-zoom-in').addEventListener('click', () => { state.zoom = Math.min(6, state.zoom * 1.5); paintCalibrate(); $('cal-zoom').textContent = `${state.zoom.toFixed(2)}×`; });
  $('cal-zoom-out').addEventListener('click', () => { state.zoom = Math.max(1, state.zoom / 1.5); paintCalibrate(); $('cal-zoom').textContent = `${state.zoom.toFixed(2)}×`; });
  $('cal-lock').addEventListener('click', () => {
    if (!state.coinCircle) {
      $('cal-status').textContent = 'Tap the coin first';
      $('cal-status').className = 'fine status failed';
      return;
    }
    $('cal-chip').textContent = `${state.coin.name} • ${state.coin.diameter}mm`;
    show('screen-measure');
    requestAnimationFrame(() => { paintMeasure(); refreshReadings(); });
  });

  // Measurement
  beginMeasureCanvas();
  for (const btn of document.querySelectorAll('.mode')) {
    btn.addEventListener('click', () => setMode(btn.dataset.mode));
  }
  $('measure-back').addEventListener('click', () => show('screen-photo'));
  $('act-undo').addEventListener('click', undo);
  $('act-clear').addEventListener('click', clearAll);
  $('act-cad').addEventListener('click', showExport);
  $('act-share').addEventListener('click', shareImage);
  $('unit-toggle').addEventListener('click', () => {
    state.unitSystem = state.unitSystem === 'metric' ? 'imperial' : 'metric';
    $('unit-toggle').textContent = state.unitSystem === 'metric' ? 'mm' : 'in';
    refreshReadings();
  });

  // Help
  $('btn-help').addEventListener('click', () => openSheet('sheet-help'));
  $('help-close').addEventListener('click', () => closeSheet('sheet-help'));

  // Export
  $('export-close').addEventListener('click', () => closeSheet('sheet-export'));
  $('dl-dxf').addEventListener('click', () => state.bundle && download(`${state.bundle.name}.dxf`, state.bundle.dxf, 'application/dxf'));
  $('dl-script').addEventListener('click', () => state.bundle && download(`${state.bundle.name}.solidcraft.json`, state.bundle.script, 'application/json'));
  $('dl-svg').addEventListener('click', () => state.bundle && download(`${state.bundle.name}-trace.svg`, state.bundle.svg, 'image/svg+xml'));

  // Sheets close on backdrop tap
  for (const sheet of document.querySelectorAll('.sheet')) {
    sheet.addEventListener('click', (event) => {
      if (event.target === sheet) sheet.classList.remove('open');
    });
  }

  window.addEventListener('resize', () => {
    if ($('screen-calibrate').classList.contains('active')) paintCalibrate();
    if ($('screen-measure').classList.contains('active')) { paintMeasure(); refreshReadings(); }
  });

  // Swipe the mode row to cycle tools, like the app's mode swipe.
  const modesEl = document.querySelector('.modes');
  let touchStart = null;
  modesEl.addEventListener('touchstart', (e) => { touchStart = e.touches[0].clientX; }, { passive: true });
  modesEl.addEventListener('touchend', (e) => {
    if (touchStart === null) return;
    const dx = e.changedTouches[0].clientX - touchStart;
    touchStart = null;
    if (Math.abs(dx) < 50) return;
    const i = MODES.indexOf(state.mode);
    setMode(MODES[(i + (dx < 0 ? 1 : MODES.length - 1)) % MODES.length]);
  });
}

function setMode(mode) {
  state.mode = mode;
  state.points = [];
  state.cursor = null;
  for (const btn of document.querySelectorAll('.mode')) {
    btn.setAttribute('aria-selected', String(btn.dataset.mode === mode));
  }
  paintMeasure();
}

async function shareImage() {
  const canvas = $('measure-canvas');
  const blob = await new Promise((resolve) => canvas.toBlob(resolve, 'image/jpeg', 0.92));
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
  // The wasm URL carries the same build stamp as the module: without it a browser serves
  // the previous binary from cache and the glue calls exports that are not there.
  await init(new URL('./wasm/panhandler_bg.wasm?v=BUILD', import.meta.url));

  const [coins, quotes] = await Promise.all([
    fetch('./coins.json').then((r) => r.json()),
    fetch('./quotes.json').then((r) => r.json()),
  ]);
  state.coins = coins;
  state.quotes = quotes;

  const quarter = coins.flatMap((c) => c.coins).find((c) => c.name === 'Quarter' && c.currency === 'USD');
  setCoin(quarter ?? coins[0].coins[0]);

  renderQuote();
  wire();
  setMode('distance');
  show('screen-quote');

  // Exposed for tests and for anyone poking at it from the console.
  window.__ph = state;

  // Deep link straight into a screen for testing: ?screen=measure
  const wanted = new URLSearchParams(location.search).get('screen');
  if (wanted) show(`screen-${wanted}`);
}

main().catch((err) => {
  console.error(err);
  document.body.innerHTML = `<pre style="padding:24px;color:#ff9f0a">${err.message}</pre>`;
});
