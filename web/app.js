// PanHandler web — coin-calibrated tracing that exports SolidCraft files.
//
// Everything geometric comes from the Rust core compiled to WebAssembly (../rust). This file
// is only canvas plumbing: photo → tap the coin → trace the outline → download the bundle.

import init, {
  build_bundle_json,
  calibration_from_fit_json,
  coins_json,
  fit_coin_json,
  version,
} from './wasm/panhandler.js';

const canvas = document.getElementById('stage');
const ctx = canvas.getContext('2d', { willReadFrequently: true });
const statusEl = document.getElementById('status');
const fitHint = document.getElementById('fit-hint');
const coinSelect = document.getElementById('coin');
const thicknessInput = document.getElementById('thickness');

const readout = {
  scale: document.getElementById('r-scale'),
  size: document.getElementById('r-size'),
  curves: document.getElementById('r-curves'),
  coin: document.getElementById('r-coin'),
};
const buttons = {
  dxf: document.getElementById('dl-dxf'),
  script: document.getElementById('dl-script'),
  svg: document.getElementById('dl-svg'),
};
const commandEl = document.getElementById('command');
document.getElementById('build').textContent = 'core loading…';

/** Everything the UI holds, in one place. */
const state = {
  image: null,
  /** Canvas → original image pixel scale. */
  scale: 1,
  coin: null, // { cx, cy, r, confidence } in ORIGINAL image pixels
  coinDef: null, // the entry from the coin table
  points: [], // traced outline, original image pixels
  closed: false,
  bundle: null,
  hover: null,
};

// ---------------------------------------------------------------- coin table

let categories = [];

function fillCoins() {
  const groups = new Map();
  for (const cat of categories) {
    for (const coin of cat.coins) {
      if (!groups.has(coin.country)) groups.set(coin.country, []);
      groups.get(coin.country).push(coin);
    }
  }
  const frag = document.createDocumentFragment();
  for (const country of [...groups.keys()].sort()) {
    const group = document.createElement('optgroup');
    group.label = country;
    for (const coin of groups.get(country)) {
      const opt = document.createElement('option');
      opt.value = `${coin.name}|${coin.currency}`;
      opt.textContent = `${coin.name} — ${coin.diameter_mm} mm`;
      group.append(opt);
    }
    frag.append(group);
  }
  coinSelect.append(frag);

  // Default to a quarter: the coin the whole pipeline was verified against.
  const us = categories.find((c) => c.label.startsWith('United States'));
  const quarter = us?.coins.find((c) => c.name === 'Quarter');
  if (quarter) coinSelect.value = `Quarter|USD`;
}

function selectedCoin() {
  const [name, currency] = coinSelect.value.split('|');
  for (const cat of categories) {
    for (const coin of cat.coins) {
      if (coin.name === name && coin.currency === currency) return coin;
    }
  }
  return null;
}

// ---------------------------------------------------------------- canvas

function setStatus(text, kind = '') {
  statusEl.textContent = text;
  statusEl.className = `status ${kind}`;
}

function draw() {
  if (!state.image) return;
  const { image, scale } = state;
  ctx.setTransform(1, 0, 0, 1, 0, 0);
  ctx.clearRect(0, 0, canvas.width, canvas.height);
  ctx.drawImage(image, 0, 0, image.width * scale, image.height * scale);

  const s = scale;

  // The fitted coin.
  if (state.coin) {
    ctx.beginPath();
    ctx.arc(state.coin.cx * s, state.coin.cy * s, state.coin.r * s, 0, Math.PI * 2);
    ctx.strokeStyle = '#f5b800';
    ctx.lineWidth = 2.5;
    ctx.stroke();
    ctx.beginPath();
    ctx.arc(state.coin.cx * s, state.coin.cy * s, 3, 0, Math.PI * 2);
    ctx.fillStyle = '#f5b800';
    ctx.fill();
  }

  // The traced outline.
  const pts = state.points;
  if (pts.length) {
    ctx.beginPath();
    ctx.moveTo(pts[0].x * s, pts[0].y * s);
    for (const p of pts.slice(1)) ctx.lineTo(p.x * s, p.y * s);
    if (state.closed) ctx.closePath();
    else if (state.hover) ctx.lineTo(state.hover.x * s, state.hover.y * s);
    ctx.strokeStyle = '#00d47e';
    ctx.lineWidth = 2;
    ctx.stroke();

    ctx.fillStyle = '#00d47e';
    for (const p of pts) {
      ctx.beginPath();
      ctx.arc(p.x * s, p.y * s, 3.5, 0, Math.PI * 2);
      ctx.fill();
    }
  }
}

function fitCanvas() {
  const img = state.image;
  if (!img) return;
  const maxWidth = canvas.parentElement.clientWidth || 900;
  const scale = Math.min(1, maxWidth / img.width);
  canvas.width = Math.round(img.width * scale);
  canvas.height = Math.round(img.height * scale);
  state.scale = scale;
  draw();
}

/** Canvas event → original image pixels. */
function toImage(event) {
  const rect = canvas.getBoundingClientRect();
  const x = ((event.clientX - rect.left) / rect.width) * canvas.width;
  const y = ((event.clientY - rect.top) / rect.height) * canvas.height;
  return { x: x / state.scale, y: y / state.scale };
}

// ---------------------------------------------------------------- coin fit

function fitCoinAt(point) {
  const { image } = state;
  const full = document.createElement('canvas');
  full.width = image.width;
  full.height = image.height;
  const fullCtx = full.getContext('2d', { willReadFrequently: true });
  fullCtx.drawImage(image, 0, 0);
  const { data } = fullCtx.getImageData(0, 0, image.width, image.height);

  const result = JSON.parse(fit_coin_json(new Uint8Array(data.buffer), image.width, image.height, point.x, point.y));
  if (!result.ok) {
    state.coin = null;
    setStatus(`No coin edge found there — ${result.error}. Tap the coin's centre.`, 'failed');
    draw();
    return;
  }

  state.coin = { cx: result.cx, cy: result.cy, r: result.r, confidence: result.confidence };
  const coin = selectedCoin();
  if (coin) {
    const cal = JSON.parse(calibration_from_fit_json(result.r, coin.diameter_mm));
    if (cal.ok) {
      setStatus(
        `Coin found: ⌀ ${(result.r * 2).toFixed(1)} px → ${cal.pixels_per_mm.toFixed(3)} px/mm ` +
          `(confidence ${result.confidence.toFixed(2)}). Now click points to trace the outline.`,
        'found',
      );
    }
  }
  fitHint.textContent = 'Tap the coin again to re-fit, or trace the outline on the photo.';
  draw();
  refreshBundle();
}

// ---------------------------------------------------------------- tracing

function addPoint(point) {
  if (state.closed) {
    state.points = [];
    state.closed = false;
    state.bundle = null;
    buttons.dxf.disabled = buttons.script.disabled = buttons.svg.disabled = true;
  }
  state.points.push(point);
  setStatus(`${state.points.length} point(s). Press Enter or double-click to close the outline.`);
  draw();
}

function closeOutline() {
  if (state.points.length < 3) {
    setStatus('Trace at least three points before closing.', 'failed');
    return;
  }
  state.closed = true;
  draw();
  refreshBundle();
}

function undoPoint() {
  if (state.closed) {
    state.closed = false;
  } else {
    state.points.pop();
  }
  draw();
  refreshBundle();
}

// ---------------------------------------------------------------- bundle

function sessionJson() {
  const { image, coin, coinDef, points } = state;
  const pxPerMm = coin ? (coin.r * 2) / coinDef.diameter_mm : 1;
  return JSON.stringify({
    image_width: image.width,
    image_height: image.height,
    calibration: { pixels_per_unit: pxPerMm, unit: 'mm', calibration_type: 'coin' },
    coin_circle: coin
      ? {
          center_x: coin.cx,
          center_y: coin.cy,
          radius: coin.r,
          coin_name: coinDef.name,
          coin_diameter_mm: coinDef.diameter_mm,
        }
      : null,
    measurements:
      points.length >= 3
        ? [{ id: 'outline', mode: 'polygon', is_closed: true, label: 'Outline', points }]
        : [],
    label: 'PanHandler',
  });
}

function refreshBundle() {
  const { image, coin, points } = state;
  if (!image || !coin || points.length < 3) {
    readout.scale.textContent = coin ? '—' : '—';
    readout.size.textContent = '—';
    readout.curves.textContent = '—';
    readout.coin.textContent = coin ? '—' : '—';
    buttons.dxf.disabled = buttons.script.disabled = buttons.svg.disabled = true;
    commandEl.hidden = true;
    return;
  }

  const thickness = Number(thicknessInput.value) || 3;
  let result;
  try {
    result = JSON.parse(build_bundle_json(sessionJson(), thickness, null, null));
  } catch (err) {
    setStatus(`Build failed: ${err.message}`, 'failed');
    return;
  }
  if (!result.ok) {
    setStatus(`Build failed: ${result.error}`, 'failed');
    return;
  }

  state.bundle = result;
  // Exposed for tests and for anyone who wants the JSON without a download.
  window.__phBundle = JSON.stringify(result);
  const b = result.bounds_mm;
  readout.scale.textContent = `${result.mm_per_pixel.toFixed(4)} mm/px`;
  readout.size.textContent = `${(b.max_x - b.min_x).toFixed(2)} × ${(b.max_y - b.min_y).toFixed(2)} mm`;
  readout.curves.textContent = String(result.curves);
  readout.coin.textContent = result.coin_mm
    ? `${result.coin_mm.name} · ${result.coin_mm.diameter_mm} mm`
    : 'none';

  buttons.dxf.disabled = buttons.script.disabled = buttons.svg.disabled = false;
  commandEl.hidden = false;
  commandEl.textContent = `solidcraft-cli run ${result.name}.solidcraft.json --save ${result.name}.sc`;
  setStatus(
    `Ready: ${(b.max_x - b.min_x).toFixed(2)} × ${(b.max_y - b.min_y).toFixed(2)} mm at ${thickness} mm thick.`,
    'found',
  );
}

// ---------------------------------------------------------------- downloads

function download(filename, body, mime) {
  const blob = new Blob([body], { type: mime });
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = filename;
  a.click();
  setTimeout(() => URL.revokeObjectURL(url), 4000);
}

// ---------------------------------------------------------------- wiring

function wire() {
  fillCoins();

  document.getElementById('photo').addEventListener('change', (event) => {
    const file = event.target.files?.[0];
    if (!file) return;
    const url = URL.createObjectURL(file);
    const img = new Image();
    img.onload = () => {
      state.image = img;
      state.coin = null;
      state.points = [];
      state.closed = false;
      state.bundle = null;
      fitCanvas();
      setStatus('Photo loaded. Tap the coin in the photo.');
      fitHint.textContent = "Tap the coin's centre in the photo — the edge is measured, not eyeballed.";
      refreshBundle();
    };
    img.onerror = () => setStatus('That file could not be read as an image.', 'failed');
    img.src = url;
  });

  canvas.addEventListener('click', (event) => {
    if (!state.image) return;
    const point = toImage(event);
    if (!state.coin) {
      fitCoinAt(point);
    } else {
      addPoint(point);
    }
  });

  canvas.addEventListener('dblclick', (event) => {
    event.preventDefault();
    closeOutline();
  });

  canvas.addEventListener('mousemove', (event) => {
    if (!state.points.length || state.closed) return;
    state.hover = toImage(event);
    draw();
  });

  window.addEventListener('keydown', (event) => {
    if (event.key === 'Enter') {
      event.preventDefault();
      closeOutline();
    } else if (event.key === 'Backspace' || event.key === 'z') {
      if (event.metaKey || event.ctrlKey || event.key === 'Backspace') {
        event.preventDefault();
        undoPoint();
      }
    }
  });

  coinSelect.addEventListener('change', () => {
    state.coinDef = selectedCoin();
    if (state.coin && state.coinDef) {
      const cal = JSON.parse(calibration_from_fit_json(state.coin.r, state.coinDef.diameter_mm));
      if (cal.ok) setStatus(`Coin changed: ${cal.pixels_per_mm.toFixed(3)} px/mm.`, 'found');
    }
    refreshBundle();
  });

  thicknessInput.addEventListener('input', refreshBundle);

  buttons.dxf.addEventListener('click', () => {
    if (state.bundle) download(`${state.bundle.name}.dxf`, state.bundle.dxf, 'application/dxf');
  });
  buttons.script.addEventListener('click', () => {
    if (state.bundle) download(`${state.bundle.name}.solidcraft.json`, state.bundle.script, 'application/json');
  });
  buttons.svg.addEventListener('click', () => {
    if (state.bundle) download(`${state.bundle.name}-trace.svg`, state.bundle.svg, 'image/svg+xml');
  });

  window.addEventListener('resize', () => {
    if (state.image) fitCanvas();
  });

  state.coinDef = selectedCoin();
}

// The wasm module must be initialised before any `*_json()` call, so the table is loaded
// once inside `main` rather than at module scope.
async function main() {
  await init();
  categories = JSON.parse(coins_json());
  document.getElementById('build').textContent = `core ${version()}`;
  wire();
}

main().catch((err) => {
  console.error(err);
  setStatus(`Could not load the geometry engine: ${err.message}`, 'failed');
});
