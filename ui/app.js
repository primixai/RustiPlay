/* RustiPlay frontend */

const IS_TAURI = !!window.__TAURI__;
const invoke = IS_TAURI ? window.__TAURI__.core.invoke : window.__MOCK_INVOKE__;
const fileSrc = IS_TAURI ? window.__TAURI__.core.convertFileSrc : window.__MOCK_SRC__;
const win = IS_TAURI ? window.__TAURI__.window.getCurrentWindow() : null;

const $ = (s, r = document) => r.querySelector(s);
const $$ = (s, r = document) => Array.from(r.querySelectorAll(s));

/* ------------------------------------------------------------------ */
/* Icons + constants                                                   */
/* ------------------------------------------------------------------ */

const ICON = {
  play: '<svg viewBox="0 0 20 20" width="18" height="18"><path d="M7.2 4.9v10.2a.5.5 0 0 0 .77.42l7.6-5.1a.5.5 0 0 0 0-.84l-7.6-5.1a.5.5 0 0 0-.77.42Z" fill="currentColor"/></svg>',
  pause: '<svg viewBox="0 0 20 20" width="18" height="18"><rect x="5" y="4.5" width="3.4" height="11" rx="1.1" fill="currentColor"/><rect x="11.6" y="4.5" width="3.4" height="11" rx="1.1" fill="currentColor"/></svg>',
  vol: '<svg viewBox="0 0 20 20" width="17" height="17" fill="none"><path d="M3.5 7.8v4.4h2.8l3.7 3V4.8l-3.7 3H3.5Z" fill="currentColor"/><path d="M12.6 7.3a3.8 3.8 0 0 1 0 5.4M14.8 5a6.8 6.8 0 0 1 0 10" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/></svg>',
  mute: '<svg viewBox="0 0 20 20" width="17" height="17" fill="none"><path d="M3.5 7.8v4.4h2.8l3.7 3V4.8l-3.7 3H3.5Z" fill="currentColor"/><path d="M12.8 8l4 4m0-4-4 4" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/></svg>',
  pip: '<svg viewBox="0 0 20 20" width="17" height="17" fill="none"><rect x="2.8" y="4.2" width="14.4" height="11.6" rx="2.2" stroke="currentColor" stroke-width="1.5"/><rect x="10" y="9.4" width="5.4" height="4.2" rx="1" fill="currentColor"/></svg>',
  fs: '<svg viewBox="0 0 20 20" width="17" height="17" fill="none"><path d="M3.8 7.4V4.8a1 1 0 0 1 1-1h2.6M16.2 7.4V4.8a1 1 0 0 0-1-1h-2.6M3.8 12.6v2.6a1 1 0 0 0 1 1h2.6M16.2 12.6v2.6a1 1 0 0 1-1 1h-2.6" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/></svg>',
  minus: '<svg viewBox="0 0 20 20" width="16" height="16"><path d="M4.5 10h11" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/></svg>',
  plus: '<svg viewBox="0 0 20 20" width="16" height="16"><path d="M10 4.5v11M4.5 10h11" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/></svg>',
  left: '<svg viewBox="0 0 20 20" width="16" height="16" fill="none"><path d="M12.2 4.8 7 10l5.2 5.2" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/></svg>',
  right: '<svg viewBox="0 0 20 20" width="16" height="16" fill="none"><path d="M7.8 4.8 13 10l-5.2 5.2" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/></svg>',
  tick: '<svg class="tick" viewBox="0 0 16 16" width="13" height="13" fill="none"><path d="M3.2 8.4l3 3 6.6-6.8" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/></svg>',
  music: '<svg viewBox="0 0 24 24" fill="none"><path d="M9 17.5V6.8l9-2v10.4" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round"/><circle cx="7" cy="17.5" r="2.2" stroke="currentColor" stroke-width="1.6"/><circle cx="16" cy="15.2" r="2.2" stroke="currentColor" stroke-width="1.6"/></svg>',
  close: '<svg viewBox="0 0 16 16" width="11" height="11" fill="none"><path d="M3.5 3.5l9 9m0-9-9 9" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/></svg>',
};

const KIND_COLOR = {
  pdf: '#b8a6ff', doc: '#b8a6ff', sheet: '#8fe3d2', image: '#8fe3d2',
  video: '#b8a6ff', audio: '#8fe3d2', text: '#9b9ba6', unknown: '#9b9ba6',
};
const KIND_CHIP = { pdf: 'PDF', doc: 'DOC', sheet: 'XLS', image: 'IMG', video: 'VID', audio: 'AUD', text: 'TXT', unknown: 'FILE' };
const KIND_ICON = {
  pdf: '<svg viewBox="0 0 20 20" width="16" height="16" fill="none"><path d="M5.4 2.6h6.2l3.2 3.3v10.3a1.2 1.2 0 0 1-1.2 1.2H5.4a1.2 1.2 0 0 1-1.2-1.2V3.8a1.2 1.2 0 0 1 1.2-1.2Z" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/><path d="M11.2 2.8v3.4h3.4" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/><path d="M7 11.2h6M7 14h4" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/></svg>',
  doc: '<svg viewBox="0 0 20 20" width="16" height="16" fill="none"><rect x="3.6" y="3.4" width="12.8" height="13.2" rx="2" stroke="currentColor" stroke-width="1.5"/><path d="M6.8 7.6h6.4M6.8 10.4h6.4M6.8 13.2h4" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/></svg>',
  sheet: '<svg viewBox="0 0 20 20" width="16" height="16" fill="none"><rect x="3.4" y="4" width="13.2" height="12" rx="2" stroke="currentColor" stroke-width="1.5"/><path d="M3.4 8.2h13.2M3.4 12.2h13.2M8 4v12" stroke="currentColor" stroke-width="1.5"/></svg>',
  image: '<svg viewBox="0 0 20 20" width="16" height="16" fill="none"><rect x="2.8" y="4.2" width="14.4" height="11.6" rx="2.2" stroke="currentColor" stroke-width="1.5"/><circle cx="7.4" cy="8.4" r="1.3" stroke="currentColor" stroke-width="1.4"/><path d="M3.8 14 8 10l3 2.7 2.3-2 3 3" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/></svg>',
  video: '<svg viewBox="0 0 20 20" width="16" height="16" fill="none"><rect x="2.8" y="4.6" width="14.4" height="10.8" rx="2.4" stroke="currentColor" stroke-width="1.5"/><path d="M8.6 7.8v4.4l3.8-2.2-3.8-2.2Z" fill="currentColor"/></svg>',
  audio: '<svg viewBox="0 0 20 20" width="16" height="16" fill="none"><path d="M8 14.6V5.6l7-1.6v8.6" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/><circle cx="6.2" cy="14.6" r="1.9" stroke="currentColor" stroke-width="1.5"/><circle cx="13.2" cy="12.6" r="1.9" stroke="currentColor" stroke-width="1.5"/></svg>',
  text: '<svg viewBox="0 0 20 20" width="16" height="16" fill="none"><path d="M4 6h12M4 10h12M4 14h7.5" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/></svg>',
  unknown: '<svg viewBox="0 0 20 20" width="16" height="16" fill="none"><circle cx="10" cy="10" r="7.2" stroke="currentColor" stroke-width="1.5"/><path d="M8 8.1a2.1 2.1 0 1 1 3.2 1.8c-.7.4-1.2.9-1.2 1.8" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/><circle cx="10" cy="14" r=".9" fill="currentColor"/></svg>',
};
function kindIcon(kind) { return KIND_ICON[kind] || KIND_ICON.unknown; }

// One logo per file format, like a media player shows a format badge.
const EXT_COLOR = {};
const extColors = (color, exts) => exts.split(' ').forEach((e) => { EXT_COLOR[e] = color; });
extColors('#e06c5a', 'pdf');
extColors('#6a9bcc', 'docx docm dotx doc odt rtf');
extColors('#c08a5a', 'txt md markdown log nfo asc tex diff patch');
extColors('#b8865f', 'json xml yaml yml ini toml cfg conf env properties');
extColors('#7fa8c9', 'html htm css scss less vue svelte');
extColors('#d9b25a', 'js mjs cjs ts tsx jsx');
extColors('#c9a26b', 'py rs c h cc cpp hpp cs java kt go php rb swift lua pl r sql sh bash zsh bat cmd ps1');
extColors('#7fa650', 'xlsx xlsm xls xlsb ods csv tsv');
extColors('#d99a4e', 'png jpg jpeg jfif bmp ico');
extColors('#b07cd6', 'gif webp avif apng svg');
extColors('#9b7cf0', 'mp4 m4v');
extColors('#7f8cf0', 'mkv opus');
extColors('#6c9fe8', 'webm ogv');
extColors('#d07f5a', 'mov m4a');
extColors('#e06c5a', 'avi');
extColors('#c98bd9', 'wmv asf aac');
extColors('#e89a4e', 'flv mp3');
extColors('#b58cf0', 'mpg mpeg mid midi weba');
extColors('#8fa6e0', 'm2ts mts');
extColors('#c0a060', '3gp divx vob rm rmvb');
extColors('#4fb7a8', 'wav');
extColors('#5aa6c9', 'flac');
extColors('#9b7cf0', 'ogg oga');
extColors('#7fa650', 'wma aiff aif');

function extColor(ext, kind) {
  const e = (ext || '').toLowerCase();
  return EXT_COLOR[e] || KIND_COLOR[kind] || KIND_COLOR.unknown;
}

function fileLogo(ext, kind) {
  const e = (ext || '').toLowerCase();
  const color = extColor(e, kind);
  const k = kind || EXT[e] || 'unknown';
  const glyph = (KIND_ICON[k] || KIND_ICON.unknown)
    .replace(/width="16" height="16"/g, 'width="20" height="20"')
    .replace(/stroke="currentColor"/g, `stroke="${color}"`)
    .replace(/fill="currentColor"/g, `fill="${color}"`);
  return `<svg viewBox="0 0 32 32" width="28" height="28" aria-hidden="true"><rect x="1.5" y="1.5" width="29" height="29" rx="7" fill="${color}" fill-opacity="0.16" stroke="${color}" stroke-opacity="0.55" stroke-width="1.4"/><g transform="translate(6,6)">${glyph}</g></svg>`;
}
const KIND_NAME = {
  pdf: 'PDF document', doc: 'Document', sheet: 'Spreadsheet', image: 'Photo',
  video: 'Video', audio: 'Audio', text: 'Text file', unknown: 'File',
};

const EXT = {};
const addExt = (kind, list) => list.split(' ').forEach((e) => { EXT[e] = kind; });
addExt('pdf', 'pdf');
addExt('doc', 'docx docm dotx doc rtf odt');
addExt('sheet', 'xlsx xlsm xls xlsb ods csv tsv');
addExt('text', 'txt md markdown log json xml yaml yml ini toml cfg conf env js mjs cjs ts tsx jsx rs py c h cc cpp hpp cs java kt go php rb swift lua pl r sql css scss less html htm vue svelte sh bash zsh bat cmd ps1 srt vtt ass lrc nfo asc tex diff patch gradle properties');
addExt('image', 'png jpg jpeg jfif gif webp bmp svg ico avif apng');
addExt('video', 'mp4 m4v webm ogv mov mkv avi wmv flv m2ts mts mpg mpeg 3gp divx vob rm rmvb asf');
addExt('audio', 'mp3 wav flac ogg oga opus m4a aac weba wma aiff aif mid midi');

const SPEEDS = [0.5, 0.75, 1, 1.25, 1.5, 1.75, 2];
const SIDE_KEY = 'rustiplay.sidebar.v1';
const SIDE_MODES = ['expanded', 'compact', 'hidden'];
const SIDE_TIP = { expanded: 'Make sidebar compact', compact: 'Hide sidebar', hidden: 'Show sidebar' };

/* ------------------------------------------------------------------ */
/* Helpers                                                             */
/* ------------------------------------------------------------------ */

function fmtBytes(n) {
  if (n === null || n === undefined || isNaN(n)) return '';
  if (n < 1024) return `${n} B`;
  if (n < 1024 * 1024) return `${(n / 1024).toFixed(n < 10240 ? 1 : 0)} KB`;
  if (n < 1024 * 1024 * 1024) return `${(n / 1024 / 1024).toFixed(1)} MB`;
  return `${(n / 1024 / 1024 / 1024).toFixed(2)} GB`;
}
function fmtTime(sec) {
  if (!isFinite(sec) || sec < 0) sec = 0;
  sec = Math.floor(sec);
  const h = Math.floor(sec / 3600), m = Math.floor((sec % 3600) / 60), s = sec % 60;
  const ss = String(s).padStart(2, '0');
  return h > 0 ? `${h}:${String(m).padStart(2, '0')}:${ss}` : `${m}:${ss}`;
}
function fmtDate(unixSec) {
  if (!unixSec) return '';
  const d = new Date(unixSec * 1000);
  try {
    return d.toLocaleDateString(undefined, { day: 'numeric', month: 'short', year: 'numeric' });
  } catch { return d.toDateString(); }
}
function shortDir(dir) {
  if (!dir) return '';
  const parts = dir.split(/[\\/]/).filter(Boolean);
  return parts.length > 2 ? '…\\' + parts.slice(-2).join('\\') : dir;
}
function errText(e) {
  if (!e) return 'Unknown error.';
  if (typeof e === 'string') return e;
  return e.message || String(e);
}
function colName(i) {
  let s = '';
  i += 1;
  while (i > 0) { const r = (i - 1) % 26; s = String.fromCharCode(65 + r) + s; i = Math.floor((i - 1) / 26); }
  return s;
}

/* ------------------------------------------------------------------ */
/* State + toast                                                       */
/* ------------------------------------------------------------------ */

const state = { seq: 0, cleanup: null, keyHandler: null, current: null, view: 'home', assoc: null };

function toast(msg, type = 'info') {
  const box = $('#toasts');
  const t = document.createElement('div');
  t.className = `toast toast-${type}`;
  const dot = document.createElement('span');
  dot.className = 'toast-dot';
  const txt = document.createElement('span');
  txt.textContent = msg;
  t.append(dot, txt);
  box.appendChild(t);
  while (box.children.length > 3) box.firstChild.remove();
  setTimeout(() => {
    t.classList.add('out');
    setTimeout(() => t.remove(), 220);
  }, 2800);
}

/* ------------------------------------------------------------------ */
/* Sidebar / navigation                                                */
/* ------------------------------------------------------------------ */

function getSideMode() {
  try {
    const v = localStorage.getItem(SIDE_KEY);
    return SIDE_MODES.includes(v) ? v : 'expanded';
  } catch { return 'expanded'; }
}

function applySide(mode, save = true) {
  if (!SIDE_MODES.includes(mode)) mode = 'expanded';
  $('#shell').dataset.side = mode;
  const btn = $('#sideToggle');
  if (btn) {
    btn.title = `${SIDE_TIP[mode]} (Ctrl B)`;
    btn.setAttribute('aria-label', SIDE_TIP[mode]);
  }
  if (save) { try { localStorage.setItem(SIDE_KEY, mode); } catch {} }
}

function cycleSide() {
  const cur = $('#shell').dataset.side || 'expanded';
  applySide(SIDE_MODES[(SIDE_MODES.indexOf(cur) + 1) % SIDE_MODES.length]);
}

function setView(view) {
  state.view = view;
  $('#homeView').hidden = view !== 'home';
  $('#viewerView').hidden = view !== 'viewer';
  $('#ytView').hidden = view !== 'yt';
  $('#homeNav').classList.toggle('active', view === 'home');
  $('#railHome').classList.toggle('active', view === 'home');
  $('#ytNav').classList.toggle('active', view === 'yt');
  $('#railYt').classList.toggle('active', view === 'yt');
  if (view === 'yt') { refreshYtStatus(); ytResetDownloadArea(); }
}

function cleanupCurrent() {
  if (state.cleanup) {
    try { state.cleanup(); } catch (e) { console.warn(e); }
  }
  state.cleanup = null;
  state.keyHandler = null;
  state.saveText = null;
}

async function goHome() {
  if (state.dirty && !(await confirmDiscard())) return;
  state.dirty = false;
  state.saveText = null;
  state.seq += 1;
  cleanupCurrent();
  state.current = null;
  NAV.prev.path = null;
  NAV.next.path = null;
  const prevBtn = $('#prevBtn');
  if (prevBtn) prevBtn.hidden = true;
  const nextBtn = $('#nextBtn');
  if (nextBtn) nextBtn.hidden = true;
  $('#stage').innerHTML = '';
  setTools('');
  setView('home');
  $$('.speed-menu').forEach((m) => { m.hidden = true; });
}

/* ------------------------------------------------------------------ */
/* Open flow                                                           */
/* ------------------------------------------------------------------ */

async function pickFile(kind = null) {
  try {
    const path = await invoke('pick_file', { kind: kind || null });
    if (path) openPath(path);
  } catch (e) {
    toast(errText(e), 'error');
  }
}

function setTools(html) {
  const el = $('#toolControls');
  el.innerHTML = html || '';
  return el;
}

function updateToolbar(info, kind, ext) {
  const chip = $('#fileChip');
  const e = (ext || info.ext || '').toLowerCase();
  chip.innerHTML = fileLogo(e, kind);
  chip.title = e ? `${e.toUpperCase()} · ${KIND_NAME[kind] || 'File'}` : (KIND_NAME[kind] || 'File');
  chip.style.color = extColor(e, kind);
  // restart pop animation
  chip.style.animation = 'none';
  void chip.offsetWidth;
  chip.style.animation = '';
  $('#fileName').textContent = info.name;
  $('#fileName').title = info.path || info.name;
  const parts = [KIND_NAME[kind] || 'File'];
  if (info.size !== undefined && info.size !== null) parts.push(fmtBytes(info.size));
  if (info.modified) parts.push('Modified ' + fmtDate(info.modified));
  $('#fileMeta').textContent = parts.join('  ·  ');
}

function showLoading(stage, text) {
  stage.innerHTML = '';
  const el = document.createElement('div');
  el.className = 'loading-view view-enter';
  el.innerHTML = '<div class="spinner"></div>';
  const t = document.createElement('div');
  t.className = 'loading-text';
  t.textContent = text;
  el.appendChild(t);
  stage.appendChild(el);
}

function mount(stage, seq, el) {
  if (seq !== state.seq) {
    if (el instanceof HTMLElement) el.remove();
    return false;
  }
  stage.innerHTML = '';
  stage.appendChild(el);
  return true;
}

function showError(message, path, info) {
  const stage = $('#stage');
  setTools('');
  stage.innerHTML = '';
  const el = document.createElement('div');
  el.className = 'error-view view-enter';
  el.innerHTML = `
    <div class="error-card">
      <div class="error-icon">!</div>
      <div class="error-title">Could not open this file</div>
      <div class="error-msg"></div>
      <div class="error-actions">
        <button class="btn btn-primary" data-act="pick">Open another file</button>
        <button class="btn btn-ghost" data-act="external">Open with Windows</button>
      </div>
    </div>`;
  $('.error-msg', el).textContent = message || 'Something went wrong.';
  $('[data-act="pick"]', el).addEventListener('click', () => pickFile());
  $('[data-act="external"]', el).addEventListener('click', async () => {
    if (path) { try { await invoke('open_default', { path }); } catch (e) { toast(errText(e), 'error'); } }
  });
  stage.appendChild(el);
}

function normalizePath(p) {
  // Use one slash style for Windows drive paths so recents do not duplicate.
  if (/^[A-Za-z]:[\\/]/.test(p)) return p.replace(/\//g, '\\');
  return p;
}

// Adjacent file of the same kind in the same folder (photos, videos, audio).
const NAV = {
  prev: { path: null, cmd: 'prev_media', word: 'Previous' },
  next: { path: null, cmd: 'next_media', word: 'Next' },
};
const NAV_NOUN = { image: 'photo', video: 'video', audio: 'audio' };

async function refreshNav(path, kind, seq) {
  NAV.prev.path = null;
  NAV.next.path = null;
  const btnPrev = $('#prevBtn');
  const btnNext = $('#nextBtn');
  if (btnPrev) btnPrev.hidden = true;
  if (btnNext) btnNext.hidden = true;
  const noun = NAV_NOUN[kind];
  if (!noun || !btnPrev || !btnNext) return;
  for (const key of ['prev', 'next']) {
    const btn = key === 'prev' ? btnPrev : btnNext;
    const label = `${NAV[key].word} ${noun}`;
    btn.title = label;
    btn.setAttribute('aria-label', label);
  }
  try {
    const [prev, next] = await Promise.all([
      invoke('prev_media', { path, kind }).catch(() => null),
      invoke('next_media', { path, kind }).catch(() => null),
    ]);
    if (seq !== state.seq) return;
    if (prev) { NAV.prev.path = prev; btnPrev.hidden = false; }
    if (next) { NAV.next.path = next; btnNext.hidden = false; }
  } catch {}
}

async function openPath(rawPath) {
  if (state.dirty && !(await confirmDiscard())) return;
  state.dirty = false;
  state.saveText = null;
  const path = normalizePath(rawPath);
  state.seq += 1;
  const seq = state.seq;
  cleanupCurrent();
  setTools('');
  const stage = $('#stage');
  $$('.speed-menu').forEach((m) => { m.hidden = true; });

  // Show the viewer and the loading state at once, before any file work.
  const quickName = path.split(/[\\/]/).pop() || path;
  const quickExt = quickName.includes('.') ? quickName.split('.').pop().toLowerCase() : '';
  setView('viewer');
  updateToolbar({ name: quickName, path }, EXT[quickExt] || 'unknown', quickExt);
  showLoading(stage, `Opening ${quickName}…`);

  let info;
  try {
    info = await invoke('file_info', { path });
  } catch (e) {
    state.current = { path, kind: 'unknown' };
    updateToolbar({ name: quickName, path }, 'unknown', '');
    showError(errText(e), path, null);
    return;
  }
  if (seq !== state.seq) return;

  const ext = (info.ext || '').toLowerCase();
  const kind = EXT[ext] || 'unknown';
  state.current = { path, info, kind, ext };
  updateToolbar({ ...info, path }, kind, ext);
  refreshNav(path, kind, seq);

  try {
    if (kind === 'pdf') await viewPdf(path, info, seq, stage);
    else if (kind === 'image') await viewImage(path, info, seq, stage);
    else if (kind === 'video' || kind === 'audio') await viewMedia(kind, path, info, seq, stage);
    else if (kind === 'text') await viewText(path, info, seq, stage);
    else if (kind === 'doc') await viewDoc(path, info, seq, stage);
    else if (kind === 'sheet') await viewSheet(path, info, seq, stage);
    else await viewUnknown(path, info, seq, stage);
  } catch (e) {
    if (seq === state.seq) showError(errText(e), path, info);
  }
}
window.__openPath = openPath;

/* ------------------------------------------------------------------ */
/* PDF viewer (pdf.js, lazily rendered pages)                          */
/* ------------------------------------------------------------------ */

let pdfjsLib = null;
async function getPdfjs() {
  if (!pdfjsLib) {
    pdfjsLib = await import('./vendor/pdfjs/pdf.min.mjs');
    pdfjsLib.GlobalWorkerOptions.workerSrc = './vendor/pdfjs/pdf.worker.min.mjs';
  }
  return pdfjsLib;
}

async function viewPdf(path, info, seq, stage) {
  let pdfjs;
  try {
    pdfjs = await getPdfjs();
  } catch (e) {
    if (seq === state.seq) showError('The PDF engine could not load. Reinstall RustiPlay and try again.', path, info);
    return;
  }
  if (seq !== state.seq) return;
  const loadingTask = pdfjs.getDocument({ url: fileSrc(path) });
  let pdf;
  try {
    pdf = await loadingTask.promise;
  } catch (e) {
    if (seq === state.seq) {
      showError('This PDF could not be opened. The file may be damaged or password protected.', path, info);
    }
    return;
  }
  if (seq !== state.seq) { try { pdf.destroy(); } catch {} return; }

  const wrapEl = document.createElement('div');
  wrapEl.className = 'pdf-wrap view-enter';
  wrapEl.innerHTML = '<div class="pdf-scroll"><div class="pdf-pages"></div></div>';
  if (!mount(stage, seq, wrapEl)) { try { pdf.destroy(); } catch {} return; }
  const scroll = $('.pdf-scroll', wrapEl);
  const pagesEl = $('.pdf-pages', wrapEl);

  const n = pdf.numPages;
  const dims = [];
  for (let i = 1; i <= n; i++) {
    try {
      const p = await pdf.getPage(i);
      const v = p.getViewport({ scale: 1 });
      dims.push({ w: v.width, h: v.height });
    } catch { dims.push({ w: 612, h: 792 }); }
    if (seq !== state.seq) return;
  }

  const meta = $('#fileMeta');
  if (state.current && state.current.path === path) {
    meta.textContent = `${n} page${n === 1 ? '' : 's'}  ·  PDF  ·  ${fmtBytes(info.size)}`;
  }

  const items = dims.map((d) => {
    const el = document.createElement('div');
    el.className = 'pdf-page';
    pagesEl.appendChild(el);
    return { el, w: d.w, h: d.h, rendered: false, task: null, canvas: null, scale: 0 };
  });
  const maxW = Math.max(...dims.map((d) => d.w));
  let zoom = 1;
  let destroyed = false;

  const tools = setTools(`
    <button class="icon-btn" data-act="prev" title="Previous page">${ICON.left}</button>
    <input class="page-input" id="pdfPage" value="1" inputmode="numeric" aria-label="Page number" />
    <span class="page-total">/ ${n}</span>
    <button class="icon-btn" data-act="next" title="Next page">${ICON.right}</button>
    <span class="tool-sep"></span>
    <button class="icon-btn" data-act="zoomOut" title="Zoom out">${ICON.minus}</button>
    <span class="zoom-pill" id="pdfZoom">100%</span>
    <button class="icon-btn" data-act="zoomIn" title="Zoom in">${ICON.plus}</button>
    <button class="btn btn-ghost btn-sm" data-act="fit">Fit width</button>
  `);
  const pageInput = $('#pdfPage', tools);
  const zoomLabel = $('#pdfZoom', tools);

  const fitScale = () => Math.max(0.08, (scroll.clientWidth - 88) / maxW);

  function layout() {
    const scale = fitScale() * zoom;
    for (const it of items) {
      it.el.style.width = Math.max(1, Math.floor(it.w * scale)) + 'px';
      it.el.style.height = Math.max(1, Math.floor(it.h * scale)) + 'px';
    }
  }
  function currentPageIndex() {
    const mark = scroll.scrollTop + scroll.clientHeight * 0.35;
    let cur = 0;
    for (let i = 0; i < items.length; i++) {
      if (items[i].el.offsetTop <= mark) cur = i;
    }
    return cur;
  }
  function setIndicator(i) {
    const idx = Math.min(n, Math.max(1, i));
    if (document.activeElement !== pageInput) pageInput.value = String(idx);
  }
  function clearCanvases() {
    for (const it of items) {
      if (it.task) { try { it.task.cancel(); } catch {} it.task = null; }
      if (it.canvas) { it.canvas.remove(); it.canvas = null; }
      it.el.classList.remove('done');
      it.rendered = false;
      it.scale = 0;
    }
  }
  async function renderItem(it) {
    if (destroyed || it.rendered) return;
    it.rendered = true;
    const idx = items.indexOf(it);
    const scale = fitScale() * zoom;
    it.scale = scale;
    try {
      const page = await pdf.getPage(idx + 1);
      if (destroyed || it.scale !== scale) return;
      const dpr = Math.min(window.devicePixelRatio || 1, 2.5);
      const vp = page.getViewport({ scale: scale * dpr });
      const canvas = document.createElement('canvas');
      canvas.width = Math.max(1, Math.floor(vp.width));
      canvas.height = Math.max(1, Math.floor(vp.height));
      const ctx = canvas.getContext('2d', { alpha: false });
      it.task = page.render({ canvasContext: ctx, viewport: vp });
      await it.task.promise;
      if (destroyed || it.scale !== scale) return;
      if (it.canvas) it.canvas.remove();
      it.canvas = canvas;
      it.el.appendChild(canvas);
      it.el.classList.add('done');
    } catch (e) {
      it.rendered = false;
    }
  }
  function updateVisible() {
    if (destroyed) return;
    const top = scroll.scrollTop - 900;
    const bottom = scroll.scrollTop + scroll.clientHeight + 900;
    for (const it of items) {
      const y0 = it.el.offsetTop;
      const y1 = y0 + it.el.offsetHeight;
      if (y1 >= top && y0 <= bottom && !it.rendered) renderItem(it);
    }
    setIndicator(currentPageIndex() + 1);
  }
  let ticking = false;
  function onScroll() {
    if (ticking) return;
    ticking = true;
    requestAnimationFrame(() => { ticking = false; updateVisible(); });
  }
  function goToPage(i) {
    const idx = Math.min(n - 1, Math.max(0, i));
    scroll.scrollTo({ top: Math.max(0, items[idx].el.offsetTop - 18), behavior: 'smooth' });
    setIndicator(idx + 1);
  }
  function applyZoom(next) {
    zoom = Math.min(6, Math.max(0.3, next));
    const cur = currentPageIndex();
    const it = items[cur];
    const frac = it.el.offsetHeight ? (scroll.scrollTop - it.el.offsetTop) / it.el.offsetHeight : 0;
    clearCanvases();
    layout();
    scroll.scrollTop = Math.max(0, it.el.offsetTop + frac * it.el.offsetHeight);
    zoomLabel.textContent = Math.round(zoom * 100) + '%';
    updateVisible();
  }

  tools.querySelector('[data-act="prev"]').addEventListener('click', () => goToPage(currentPageIndex() - 1));
  tools.querySelector('[data-act="next"]').addEventListener('click', () => goToPage(currentPageIndex() + 1));
  tools.querySelector('[data-act="zoomOut"]').addEventListener('click', () => applyZoom(zoom / 1.15));
  tools.querySelector('[data-act="zoomIn"]').addEventListener('click', () => applyZoom(zoom * 1.15));
  tools.querySelector('[data-act="fit"]').addEventListener('click', () => applyZoom(1));
  pageInput.addEventListener('focus', () => pageInput.select());
  pageInput.addEventListener('keydown', (e) => {
    if (e.key === 'Enter') {
      const v = parseInt(pageInput.value, 10);
      if (!isNaN(v)) goToPage(v - 1);
      pageInput.blur();
    } else if (e.key === 'Escape') {
      pageInput.blur();
    }
  });
  pageInput.addEventListener('blur', () => setIndicator(currentPageIndex() + 1));

  scroll.addEventListener('scroll', onScroll, { passive: true });
  scroll.addEventListener('wheel', (e) => {
    if (e.ctrlKey) {
      e.preventDefault();
      applyZoom(zoom * (e.deltaY < 0 ? 1.12 : 1 / 1.12));
    }
  }, { passive: false });

  const ro = new ResizeObserver(() => {
    if (destroyed) return;
    const cur = currentPageIndex();
    clearCanvases();
    layout();
    scroll.scrollTop = Math.max(0, items[cur].el.offsetTop);
    updateVisible();
  });
  ro.observe(scroll);

  state.keyHandler = (e) => {
    if (e.ctrlKey || e.metaKey || e.altKey) return;
    const tag = (e.target && e.target.tagName) || '';
    if (tag === 'INPUT' || tag === 'TEXTAREA') return;
    if (e.key === 'ArrowRight' || e.key === 'PageDown') { e.preventDefault(); goToPage(currentPageIndex() + 1); }
    else if (e.key === 'ArrowLeft' || e.key === 'PageUp') { e.preventDefault(); goToPage(currentPageIndex() - 1); }
    else if (e.key === '+' || e.key === '=') { e.preventDefault(); applyZoom(zoom * 1.15); }
    else if (e.key === '-') { e.preventDefault(); applyZoom(zoom / 1.15); }
    else if (e.key === '0') { e.preventDefault(); applyZoom(1); }
  };
  state.cleanup = () => {
    destroyed = true;
    ro.disconnect();
    scroll.removeEventListener('scroll', onScroll);
    for (const it of items) { if (it.task) { try { it.task.cancel(); } catch {} } }
    try { pdf.destroy(); } catch {}
  };

  layout();
  zoomLabel.textContent = '100%';
  updateVisible();
}

/* ------------------------------------------------------------------ */
/* Image viewer                                                        */
/* ------------------------------------------------------------------ */

async function viewImage(path, info, seq, stage) {
  const el = document.createElement('div');
  el.className = 'img-stage view-enter';
  el.innerHTML = '<img class="img-el" alt="" draggable="false" />';
  if (!mount(stage, seq, el)) return;
  const img = $('.img-el', el);

  const tools = setTools(`
    <button class="icon-btn" data-act="out" title="Zoom out">${ICON.minus}</button>
    <span class="zoom-pill" id="imgZoom">100%</span>
    <button class="icon-btn" data-act="in" title="Zoom in">${ICON.plus}</button>
    <button class="btn btn-ghost btn-sm" data-act="fit">Fit</button>
    <button class="btn btn-ghost btn-sm" data-act="rot" title="Rotate (R)">Rotate</button>
  `);
  const zoomLabel = $('#imgZoom', tools);

  const view = { zoom: 1, rot: 0, tx: 0, ty: 0, nw: 0, nh: 0, loaded: false, destroyed: false, autoFit: true };

  function fitZoom() {
    const sw = Math.max(80, el.clientWidth - 96);
    const sh = Math.max(80, el.clientHeight - 96);
    const sideways = Math.abs(view.rot % 180) === 90;
    const rw = sideways ? view.nh : view.nw;
    const rh = sideways ? view.nw : view.nh;
    return Math.min(1, sw / rw, sh / rh, 4);
  }
  function apply() {
    img.style.width = view.nw + 'px';
    img.style.height = view.nh + 'px';
    img.style.transform = `translate(${view.tx}px, ${view.ty}px) rotate(${view.rot}deg) scale(${view.zoom})`;
    zoomLabel.textContent = Math.round(view.zoom * 100) + '%';
  }
  function fit() {
    view.rot = 0;
    view.zoom = fitZoom();
    view.tx = 0; view.ty = 0;
    view.autoFit = true;
    apply();
  }
  function zoomTo(z) {
    view.zoom = Math.min(20, Math.max(0.02, z));
    view.autoFit = false;
    apply();
  }
  function rotate() {
    view.rot = (view.rot + 90) % 360;
    view.tx = 0; view.ty = 0;
    view.zoom = fitZoom();
    apply();
  }

  img.addEventListener('load', () => {
    if (view.destroyed) return;
    view.nw = img.naturalWidth || 800;
    view.nh = img.naturalHeight || 600;
    view.loaded = true;
    fit();
    requestAnimationFrame(() => img.classList.add('ready'));
    if (state.current && state.current.path === path) {
      $('#fileMeta').textContent = `${view.nw} × ${view.nh}  ·  ${KIND_NAME.image}  ·  ${fmtBytes(info.size)}`;
    }
  });
  img.addEventListener('error', () => {
    if (view.destroyed) return;
    if (state.current && state.current.path === path) {
      showError('This image could not be decoded. The file may be damaged or use a format Windows cannot read, such as HEIC or TIFF.', path, info);
    }
  });

  tools.querySelector('[data-act="out"]').addEventListener('click', () => zoomTo(view.zoom / 1.25));
  tools.querySelector('[data-act="in"]').addEventListener('click', () => zoomTo(view.zoom * 1.25));
  tools.querySelector('[data-act="fit"]').addEventListener('click', () => fit());
  tools.querySelector('[data-act="rot"]').addEventListener('click', () => rotate());

  // Pan
  let drag = null;
  el.addEventListener('pointerdown', (e) => {
    if (e.button !== 0 || !view.loaded) return;
    drag = { x: e.clientX, y: e.clientY, tx: view.tx, ty: view.ty, id: e.pointerId };
    el.classList.add('grabbing');
    try { el.setPointerCapture(e.pointerId); } catch {}
  });
  el.addEventListener('pointermove', (e) => {
    if (!drag) return;
    view.tx = drag.tx + (e.clientX - drag.x);
    view.ty = drag.ty + (e.clientY - drag.y);
    apply();
  });
  const endDrag = () => { drag = null; el.classList.remove('grabbing'); };
  el.addEventListener('pointerup', endDrag);
  el.addEventListener('pointercancel', endDrag);

  // Wheel zoom
  el.addEventListener('wheel', (e) => {
    if (!view.loaded) return;
    e.preventDefault();
    const factor = Math.exp(-e.deltaY * 0.0016);
    zoomTo(view.zoom * factor);
  }, { passive: false });

  el.addEventListener('dblclick', () => {
    if (!view.loaded) return;
    if (Math.abs(view.zoom - 1) < 0.01 && view.autoFit === false) fit();
    else { view.autoFit = false; zoomTo(1); }
  });

  const ro = new ResizeObserver(() => {
    if (view.destroyed || !view.loaded) return;
    if (view.autoFit || Math.abs(view.zoom - fitZoom()) < 0.02) {
      view.zoom = fitZoom();
      apply();
      view.autoFit = true;
    }
  });
  ro.observe(el);

  state.keyHandler = (e) => {
    if (e.ctrlKey || e.metaKey || e.altKey || !view.loaded) return;
    const tag = (e.target && e.target.tagName) || '';
    if (tag === 'INPUT' || tag === 'TEXTAREA') return;
    if (e.key === '+' || e.key === '=') { e.preventDefault(); zoomTo(view.zoom * 1.25); }
    else if (e.key === '-') { e.preventDefault(); zoomTo(view.zoom / 1.25); }
    else if (e.key === '0') { e.preventDefault(); fit(); }
    else if (e.key === 'r' || e.key === 'R') { rotate(); }
  };
  state.cleanup = () => {
    view.destroyed = true;
    ro.disconnect();
    img.removeAttribute('src');
  };

  img.src = fileSrc(path);
}

/* ------------------------------------------------------------------ */
/* Media player (video + audio)                                        */
/* ------------------------------------------------------------------ */

function makeSlider(el, { onInput, onCommit }) {
  let active = false;
  const valueAt = (e) => {
    const r = el.getBoundingClientRect();
    return Math.min(1, Math.max(0, (e.clientX - r.left) / Math.max(1, r.width)));
  };
  el.addEventListener('pointerdown', (e) => {
    if (e.button !== 0) return;
    active = true;
    el.classList.add('dragging');
    try { el.setPointerCapture(e.pointerId); } catch {}
    onInput(valueAt(e));
    e.stopPropagation();
  });
  el.addEventListener('pointermove', (e) => { if (active) onInput(valueAt(e)); });
  const end = (e) => {
    if (!active) return;
    active = false;
    el.classList.remove('dragging');
    const v = valueAt(e);
    onInput(v);
    if (onCommit) onCommit(v);
  };
  el.addEventListener('pointerup', end);
  el.addEventListener('pointercancel', end);
  return {
    set(v) { el.style.setProperty('--p', (Math.min(1, Math.max(0, isFinite(v) ? v : 0)) * 100).toFixed(2) + '%'); },
  };
}

function mediaControlsHTML() {
  const items = SPEEDS.map((r) =>
    `<button class="speed-item${r === 1 ? ' on' : ''}" data-rate="${r}"><span>${r === 1 ? 'Normal' : r + '×'}</span>${ICON.tick}</button>`
  ).join('');
  return `
    <button class="mc-play" title="Play / Pause (Space)" aria-label="Play or pause">${ICON.play}</button>
    <span class="mc-time"><b class="mc-cur">0:00</b> / <span class="mc-dur">0:00</span></span>
    <div class="slider mc-seek" aria-label="Seek"><div class="slider-track"><div class="slider-fill"></div><div class="slider-thumb"></div></div></div>
    <div class="mc-right">
      <button class="mc-btn mc-mute" title="Mute (M)" aria-label="Mute">${ICON.vol}</button>
      <div class="slider mc-vol" aria-label="Volume"><div class="slider-track"><div class="slider-fill"></div><div class="slider-thumb"></div></div></div>
      <div class="speed-wrap">
        <button class="mc-btn speed-btn" title="Playback speed">1×</button>
        <div class="speed-menu" hidden>${items}</div>
      </div>
      <button class="mc-btn mc-pip" title="Picture in picture" aria-label="Picture in picture">${ICON.pip}</button>
      <button class="mc-btn mc-fs" title="Fullscreen (F)" aria-label="Fullscreen">${ICON.fs}</button>
    </div>`;
}

async function viewMedia(kind, path, info, seq, stage) {
  const isVideo = kind === 'video';
  setTools('');
  const el = document.createElement('div');
  if (isVideo) {
    el.className = 'media-stage view-enter';
    el.innerHTML = `
      <video class="video-el" playsinline preload="metadata"></video>
      <div class="convert-banner" hidden><div class="spinner"></div><span class="convert-text">Converting…</span></div>
      <div class="media-controls">${mediaControlsHTML()}</div>`;
  } else {
    el.className = 'audio-stage view-enter';
    el.innerHTML = `
      <div class="audio-card">
        <div class="audio-head">
          <div class="audio-art">${ICON.music}</div>
          <div class="audio-info">
            <div class="audio-name"></div>
            <div class="audio-sub"></div>
          </div>
        </div>
        <div class="slider mc-seek" aria-label="Seek"><div class="slider-track"><div class="slider-fill"></div><div class="slider-thumb"></div></div></div>
        <div class="audio-controls">${mediaControlsHTML()}</div>
      </div>
      <div class="convert-banner" hidden><div class="spinner"></div><span class="convert-text">Converting…</span></div>
      <audio preload="metadata"></audio>`;
    const artEl = $('.audio-art', el);
    artEl.innerHTML = fileLogo(info.ext, 'audio');
    artEl.style.color = extColor(info.ext, 'audio');
    artEl.classList.add('has-logo');
    $('.audio-name', el).textContent = info.name;
    $('.audio-sub', el).textContent = `${(info.ext || 'audio').toUpperCase()}  ·  ${fmtBytes(info.size)}`;
  }
  if (!mount(stage, seq, el)) return;
  const media = el.querySelector('video, audio');
  setupMedia({ media, root: el, isVideo, path, info, seq });
}

function setupMedia({ media, root, isVideo, path, info, seq }) {
  const q = (sel) => root.querySelector(sel);
  const playBtn = q('.mc-play');
  const seek = q('.mc-seek');
  const volEl = q('.mc-vol');
  const curEl = q('.mc-cur');
  const durEl = q('.mc-dur');
  const muteBtn = q('.mc-mute');
  const rateBtn = q('.speed-btn');
  const menu = q('.speed-menu');
  const banner = q('.convert-banner');
  const art = q('.audio-art');
  const pipBtn = q('.mc-pip');
  const fsBtn = q('.mc-fs');
  if (!isVideo) {
    if (pipBtn) pipBtn.remove();
    if (fsBtn) fsBtn.remove();
  }

  let converted = false;
  let converting = false;
  let idleTimer = 0;

  const seekSlider = makeSlider(seek, {
    onInput: (v) => {
      seekSlider.set(v);
      const d = media.duration || 0;
      if (d) curEl.textContent = fmtTime(v * d);
    },
    onCommit: (v) => {
      const d = media.duration || 0;
      if (d) media.currentTime = v * d;
    },
  });

  const volSlider = makeSlider(volEl, {
    onInput: (v) => {
      media.volume = v;
      media.muted = v === 0;
      updateVolUi();
    },
  });

  function updateVolUi() {
    const shown = media.muted ? 0 : media.volume;
    volSlider.set(shown);
    if (muteBtn) muteBtn.innerHTML = shown === 0 ? ICON.mute : ICON.vol;
  }
  function updatePlayUi() {
    playBtn.innerHTML = media.paused ? ICON.play : ICON.pause;
    if (art) art.classList.toggle('playing', !media.paused);
  }
  function setRate(rate) {
    media.playbackRate = rate;
    if (rateBtn) rateBtn.textContent = `${rate}×`;
    if (menu) $$('.speed-item', menu).forEach((b) => b.classList.toggle('on', parseFloat(b.dataset.rate) === rate));
  }
  function poke() {
    if (!isVideo) return;
    root.classList.remove('idle');
    clearTimeout(idleTimer);
    if (!media.paused) idleTimer = setTimeout(() => root.classList.add('idle'), 2600);
  }
  async function toggleFs() {
    try {
      if (document.fullscreenElement) await document.exitFullscreen();
      else if (isVideo) await root.requestFullscreen();
      else await root.requestFullscreen();
    } catch {}
  }
  function fatal(msg) {
    if (banner) banner.hidden = true;
    const old = root.querySelector('.media-fatal');
    if (old) old.remove();
    const d = document.createElement('div');
    d.className = 'media-fatal';
    d.innerHTML = `
      <div class="error-card">
        <div class="error-icon">!</div>
        <div class="error-title">Cannot play this file</div>
        <div class="error-msg"></div>
        <div class="error-actions">
          <button class="btn btn-primary" data-act="pick">Open another file</button>
          <button class="btn btn-ghost" data-act="external">Open with Windows</button>
        </div>
      </div>`;
    $('.error-msg', d).textContent = msg;
    $('[data-act="pick"]', d).addEventListener('click', () => pickFile());
    $('[data-act="external"]', d).addEventListener('click', async () => {
      try { await invoke('open_default', { path }); } catch {}
    });
    root.appendChild(d);
    try { media.pause(); } catch {}
  }
  async function handleError() {
    if (converting || !media.getAttribute('src')) return;
    if (converted) { fatal('This file could not be decoded, even after conversion. It may be damaged or empty.'); return; }
    converting = true;
    if (banner) {
      banner.hidden = false;
      const t = $('.convert-text', banner);
      if (t) t.textContent = `Converting ${info.name} for playback… this can take a minute`;
    }
    try {
      const out = await invoke('convert_media', { path });
      if (seq !== state.seq) return;
      converted = true;
      converting = false;
      if (banner) banner.hidden = true;
      media.src = fileSrc(out);
      media.load();
      media.play().catch(() => {});
    } catch (e) {
      converting = false;
      fatal(errText(e));
    }
  }

  // Playback controls
  playBtn.addEventListener('click', () => {
    if (media.paused) media.play().catch(() => toast('Playback could not start for this file.', 'error'));
    else media.pause();
  });
  media.addEventListener('play', () => { updatePlayUi(); poke(); });
  media.addEventListener('pause', () => { updatePlayUi(); root.classList.remove('idle'); });
  media.addEventListener('ended', () => { updatePlayUi(); root.classList.remove('idle'); });
  media.addEventListener('loadedmetadata', () => {
    if (isFinite(media.duration)) durEl.textContent = fmtTime(media.duration);
  });
  media.addEventListener('durationchange', () => {
    if (isFinite(media.duration)) durEl.textContent = fmtTime(media.duration);
  });
  media.addEventListener('timeupdate', () => {
    if (seek.classList.contains('dragging')) return;
    const d = media.duration || 0;
    curEl.textContent = fmtTime(media.currentTime);
    seekSlider.set(d ? media.currentTime / d : 0);
  });
  media.addEventListener('error', handleError);
  media.addEventListener('loadeddata', () => { if (banner) banner.hidden = true; });

  if (muteBtn) muteBtn.addEventListener('click', () => {
    media.muted = !media.muted;
    if (!media.muted && media.volume === 0) media.volume = 0.7;
    updateVolUi();
  });
  if (menu) {
    $$('.speed-item', menu).forEach((b) => b.addEventListener('click', (e) => {
      e.stopPropagation();
      setRate(parseFloat(b.dataset.rate));
      menu.hidden = true;
    }));
  }
  if (rateBtn) rateBtn.addEventListener('click', (e) => {
    e.stopPropagation();
    if (menu) menu.hidden = !menu.hidden;
  });
  if (pipBtn) {
    if (!document.pictureInPictureEnabled) pipBtn.hidden = true;
    else pipBtn.addEventListener('click', async () => {
      try {
        if (document.pictureInPictureElement) await document.exitPictureInPicture();
        else await media.requestPictureInPicture();
      } catch { toast('Picture in picture is not available for this video.', 'error'); }
    });
  }
  if (fsBtn) fsBtn.addEventListener('click', toggleFs);

  if (isVideo) {
    root.addEventListener('pointermove', poke);
    root.addEventListener('pointerdown', poke);
    root.addEventListener('dblclick', (e) => { if (e.target === media) toggleFs(); });
  }

  media.volume = 1;
  updateVolUi();
  updatePlayUi();
  setRate(1);

  state.keyHandler = (e) => {
    if (e.ctrlKey || e.metaKey || e.altKey) return;
    const tag = (e.target && e.target.tagName) || '';
    if (tag === 'INPUT' || tag === 'TEXTAREA') return;
    switch (e.code) {
      case 'Space': case 'KeyK':
        e.preventDefault(); playBtn.click(); break;
      case 'ArrowRight':
        if (media.duration) media.currentTime = Math.min(media.duration, media.currentTime + 5);
        poke(); break;
      case 'ArrowLeft':
        media.currentTime = Math.max(0, media.currentTime - 5);
        poke(); break;
      case 'ArrowUp':
        e.preventDefault(); media.muted = false;
        media.volume = Math.min(1, media.volume + 0.05); updateVolUi(); poke(); break;
      case 'ArrowDown':
        e.preventDefault();
        media.volume = Math.max(0, media.volume - 0.05); updateVolUi(); poke(); break;
      case 'KeyM':
        media.muted = !media.muted; updateVolUi(); break;
      case 'KeyF':
        if (isVideo) { e.preventDefault(); toggleFs(); }
        break;
    }
  };

  state.cleanup = () => {
    clearTimeout(idleTimer);
    try { media.pause(); media.removeAttribute('src'); media.load(); } catch {}
    if (document.pictureInPictureElement) document.exitPictureInPicture().catch(() => {});
    if (document.fullscreenElement) document.exitFullscreen().catch(() => {});
  };

  media.src = fileSrc(path);
  media.play().catch(() => {});
}

/* ------------------------------------------------------------------ */
/* Text viewer                                                         */
/* ------------------------------------------------------------------ */

function looksBinary(text) {
  const sample = text.slice(0, 4000);
  if (!sample) return false;
  let bad = 0;
  for (let i = 0; i < sample.length; i++) {
    const c = sample.charCodeAt(i);
    if (c === 0) return true;
    if (c < 9 || (c > 13 && c < 32)) bad++;
  }
  return bad / sample.length > 0.02;
}

/* Small in-app confirm dialog. Resolves with a choice value, or null on cancel. */
function askConfirm(title, message, choices) {
  return new Promise((resolve) => {
    const modal = $('#confirmModal');
    $('#confirmTitle').textContent = title;
    $('#confirmMsg').textContent = message;
    const box = $('#confirmActions');
    box.innerHTML = '';
    let done = false;
    const finish = (val) => {
      if (done) return;
      done = true;
      modal.hidden = true;
      document.removeEventListener('keydown', onKey, true);
      modal.removeEventListener('pointerdown', onBackdrop);
      resolve(val);
    };
    const onKey = (e) => {
      if (e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); finish(null); }
    };
    const onBackdrop = (e) => { if (e.target === modal) finish(null); };
    document.addEventListener('keydown', onKey, true);
    modal.addEventListener('pointerdown', onBackdrop);
    choices.forEach((c) => {
      const b = document.createElement('button');
      b.className = 'btn ' + (c.primary ? 'btn-primary' : 'btn-ghost');
      b.textContent = c.label;
      b.addEventListener('click', () => finish(c.value));
      box.appendChild(b);
    });
    modal.hidden = false;
    const first = box.querySelector('.btn-primary') || box.querySelector('.btn');
    if (first) setTimeout(() => first.focus(), 30);
  });
}

/* Returns true when it is OK to leave the current text editor. */
async function confirmDiscard() {
  if (!state.dirty) return true;
  const choice = await askConfirm('Unsaved changes', 'Save your changes before you close this file?', [
    { label: 'Cancel', value: 'cancel' },
    { label: "Don't save", value: 'discard' },
    { label: 'Save', value: 'save', primary: true },
  ]);
  if (choice === 'save') return await state.saveText(false);
  return choice === 'discard';
}

function renderText(text, info, path, stage, opts = {}) {
  const editable = opts.editable !== false;
  const el = document.createElement('div');
  el.className = 'text-wrap view-enter';
  el.innerHTML = '<textarea class="text-edit" spellcheck="false" autocomplete="off" autocapitalize="off" wrap="off"></textarea>';
  stage.innerHTML = '';
  stage.appendChild(el);
  const ta = $('.text-edit', el);
  ta.value = text || '';
  ta.readOnly = !editable;

  let fontSize = 14;
  let wrapped = false;
  let currentPath = path || null;
  let fileName = (info && info.name) || 'Untitled.txt';
  let dirty = false;

  const tools = setTools(editable ? `
    <button class="btn btn-primary btn-sm" data-act="save" title="Save (Ctrl S)" disabled>Save</button>
    <button class="btn btn-ghost btn-sm" data-act="saveAs" title="Save as a new file (Ctrl Shift S)">Save as</button>
    <span class="tool-sep"></span>
    <button class="btn btn-ghost btn-sm" data-act="smaller" title="Smaller text">A−</button>
    <button class="btn btn-ghost btn-sm" data-act="bigger" title="Bigger text">A+</button>
    <button class="btn btn-ghost btn-sm" data-act="wrap" title="Toggle line wrap">Wrap lines</button>
  ` : `
    <button class="btn btn-ghost btn-sm" data-act="smaller" title="Smaller text">A−</button>
    <button class="btn btn-ghost btn-sm" data-act="bigger" title="Bigger text">A+</button>
    <span class="tool-sep"></span>
    <button class="btn btn-ghost btn-sm" data-act="wrap" title="Toggle line wrap">Wrap lines</button>
    <button class="btn btn-ghost btn-sm" data-act="copy" title="Copy all text">Copy</button>
  `);
  const saveBtn = tools.querySelector('[data-act="save"]');
  const applyFont = () => { ta.style.fontSize = fontSize + 'px'; };
  const activeInfo = () => (state.current && state.current.path === currentPath && state.current.info) || null;
  const updateMeta = () => {
    const val = ta.value;
    const lines = (val.match(/\n/g) || []).length + (val.length ? 1 : 0);
    const parts = [`${lines.toLocaleString()} line${lines === 1 ? '' : 's'}`, KIND_NAME.text];
    if (activeInfo()) {
      const i = activeInfo();
      if (i.size !== undefined && i.size !== null) parts.push(fmtBytes(i.size));
      if (i.modified) parts.push('Modified ' + fmtDate(i.modified));
    } else if (!currentPath) {
      parts.push('Not saved yet');
    }
    if (dirty) parts.push('Edited');
    const meta = $('#fileMeta');
    if (meta) meta.textContent = parts.join('  ·  ');
  };
  const setDirty = (d) => {
    dirty = !!d;
    if (document.body.contains(el)) state.dirty = dirty;
    if (saveBtn) saveBtn.disabled = !dirty;
    updateMeta();
  };

  const doSave = async (saveAs) => {
    const content = ta.value;
    let target = currentPath;
    try {
      if (!target || saveAs) {
        const chosen = await invoke('save_text_as', { content, name: fileName });
        if (!chosen) return false;
        target = normalizePath(chosen);
      } else {
        await invoke('save_text', { path: target, content });
      }
    } catch (e) { toast(errText(e), 'error'); return false; }
    currentPath = target;
    const stillOnScreen = document.body.contains(el);
    if (stillOnScreen) {
      let finfo = null;
      try { finfo = await invoke('file_info', { path: target }); } catch {}
      fileName = (finfo && finfo.name) || target.split(/[\\/]/).pop() || fileName;
      state.current = { path: target, info: finfo, kind: 'text', ext: (finfo && finfo.ext) || '' };
      updateToolbar({ ...(finfo || {}), name: fileName, path: target }, 'text', (finfo && finfo.ext) || 'txt');
    }
    setDirty(false);
    toast('Saved.', 'ok');
    return true;
  };

  if (editable) {
    ta.addEventListener('input', () => { if (!dirty) setDirty(true); else updateMeta(); });
    ta.addEventListener('keydown', (e) => {
      if (e.key === 'Tab' && !e.ctrlKey && !e.altKey) {
        e.preventDefault();
        const s = ta.selectionStart, en = ta.selectionEnd;
        ta.setRangeText('\t', s, en, 'end');
        ta.dispatchEvent(new Event('input', { bubbles: true }));
      }
    });
    saveBtn.addEventListener('click', () => doSave(false));
    tools.querySelector('[data-act="saveAs"]').addEventListener('click', () => doSave(true));
    state.saveText = (saveAs) => doSave(!!saveAs);
  }
  tools.querySelector('[data-act="smaller"]').addEventListener('click', () => { fontSize = Math.max(10, fontSize - 1); applyFont(); });
  tools.querySelector('[data-act="bigger"]').addEventListener('click', () => { fontSize = Math.min(28, fontSize + 1); applyFont(); });
  const wrapBtn = tools.querySelector('[data-act="wrap"]');
  wrapBtn.addEventListener('click', () => {
    wrapped = !wrapped;
    ta.classList.toggle('wrap', wrapped);
    wrapBtn.classList.toggle('is-on', wrapped);
  });
  const copyBtn = tools.querySelector('[data-act="copy"]');
  if (copyBtn) copyBtn.addEventListener('click', async () => {
    try { await navigator.clipboard.writeText(ta.value || ''); toast('Text copied to clipboard.', 'ok'); }
    catch { toast('Could not copy the text.', 'error'); }
  });
  applyFont();
  state.dirty = false;
  if (!editable) state.saveText = null;
  updateMeta();
  state.cleanup = null;
}

async function viewText(path, info, seq, stage) {
  const text = await invoke('read_text', { path });
  if (seq !== state.seq) return;
  renderText(text, info, path, stage);
}

async function startNewText() {
  if (state.dirty && !(await confirmDiscard())) return;
  state.dirty = false;
  state.saveText = null;
  state.seq += 1;
  cleanupCurrent();
  state.current = null;
  $('#stage').innerHTML = '';
  setTools('');
  setView('viewer');
  updateToolbar({ name: 'Untitled.txt', path: 'Untitled.txt' }, 'text', 'txt');
  $('#fileName').title = 'New text file';
  $$('.speed-menu').forEach((m) => { m.hidden = true; });
  renderText('', { name: 'Untitled.txt' }, null, $('#stage'));
  const ta = $('#stage .text-edit');
  if (ta) setTimeout(() => ta.focus(), 40);
}

/* ------------------------------------------------------------------ */
/* Documents (docx / odt / rtf / doc)                                  */
/* ------------------------------------------------------------------ */

async function viewDoc(path, info, seq, stage) {
  const res = await invoke('read_document', { path });
  if (seq !== state.seq) return;
  if (res.mode === 'text') {
    renderText(res.text, info, path, stage, { editable: false });
    return;
  }
  const el = document.createElement('div');
  el.className = 'doc-wrap view-enter';
  const page = document.createElement('article');
  page.className = 'doc-page';
  page.innerHTML = res.html || '';
  el.appendChild(page);
  if (!mount(stage, seq, el)) return;
  // Keep links inside the app window: open them in the system browser instead.
  page.addEventListener('click', (e) => {
    const a = e.target.closest('a');
    if (!a) return;
    e.preventDefault();
    const href = a.getAttribute('href');
    if (href && /^https?:|^mailto:/i.test(href)) window.open(href, '_blank');
  });
  state.cleanup = null;
}

/* ------------------------------------------------------------------ */
/* Spreadsheets (xlsx / xls / xlsb / ods) + CSV / TSV                  */
/* ------------------------------------------------------------------ */

const MAX_GRID_ROWS = 1500;

function buildGrid(rows, note) {
  const wrap = document.createElement('div');
  wrap.className = 'grid-scroll view-enter';
  let cols = 0;
  for (const r of rows) if (r.length > cols) cols = r.length;
  if (note) {
    const n = document.createElement('p');
    n.className = 'grid-note';
    n.textContent = note;
    wrap.appendChild(n);
  }
  const card = document.createElement('div');
  card.className = 'grid-card';
  const table = document.createElement('table');
  table.className = 'grid';

  const thead = document.createElement('thead');
  const htr = document.createElement('tr');
  const corner = document.createElement('th');
  corner.className = 'rn';
  htr.appendChild(corner);
  for (let c = 0; c < cols; c++) {
    const th = document.createElement('th');
    th.textContent = colName(c);
    htr.appendChild(th);
  }
  thead.appendChild(htr);
  table.appendChild(thead);

  const tbody = document.createElement('tbody');
  const frag = document.createDocumentFragment();
  rows.forEach((r, ri) => {
    const tr = document.createElement('tr');
    const rn = document.createElement('td');
    rn.className = 'rn';
    rn.textContent = String(ri + 1);
    tr.appendChild(rn);
    for (let c = 0; c < cols; c++) {
      const td = document.createElement('td');
      const v = r[c] === undefined || r[c] === null ? '' : String(r[c]);
      td.textContent = v;
      if (v.length > 40) td.title = v;
      tr.appendChild(td);
    }
    frag.appendChild(tr);
  });
  tbody.appendChild(frag);
  table.appendChild(tbody);
  card.appendChild(table);
  wrap.appendChild(card);
  return wrap;
}

async function viewSheet(path, info, seq, stage) {
  const ext = (info.ext || '').toLowerCase();
  if (ext === 'csv' || ext === 'tsv') {
    const text = await invoke('read_text', { path });
    if (seq !== state.seq) return;
    const firstLine = text.slice(0, text.indexOf('\n') >= 0 ? text.indexOf('\n') : 4000);
    let delim = ext === 'tsv' ? '\t' : ',';
    if (ext === 'csv') {
      const c = (firstLine.match(/,/g) || []).length;
      const s = (firstLine.match(/;/g) || []).length;
      const t = (firstLine.match(/\t/g) || []).length;
      if (s > c && s >= t) delim = ';';
      else if (t > c && t > s) delim = '\t';
    }
    const rows = parseDelimited(text, delim, MAX_GRID_ROWS);
    const truncated = rows.length >= MAX_GRID_ROWS;
    const wrapEl = document.createElement('div');
    wrapEl.className = 'sheet-view';
    const body = document.createElement('div');
    body.className = 'sheet-body';
    wrapEl.appendChild(body);
    if (!mount(stage, seq, wrapEl)) return;
    const note = `${rows.length.toLocaleString()} row${rows.length === 1 ? '' : 's'}${truncated ? ' (first ' + MAX_GRID_ROWS.toLocaleString() + ' shown)' : ''}`;
    body.appendChild(buildGrid(rows, note));
    state.cleanup = null;
    return;
  }

  const book = await invoke('read_sheet', { path });
  if (seq !== state.seq) return;
  const wrapEl = document.createElement('div');
  wrapEl.className = 'sheet-view view-enter';
  const tabs = document.createElement('div');
  tabs.className = 'sheet-tabs';
  const body = document.createElement('div');
  body.className = 'sheet-body';
  wrapEl.append(tabs, body);
  if (!mount(stage, seq, wrapEl)) return;

  let active = 0;
  function showSheet(i) {
    active = i;
    $$('.sheet-tab', tabs).forEach((t, ti) => t.classList.toggle('active', ti === i));
    const s = book.sheets[i];
    const rows = s.rows || [];
    let note = '';
    if (s.truncated) note = `Showing the first ${rows.length.toLocaleString()} rows of this sheet.`;
    else note = `${rows.length.toLocaleString()} row${rows.length === 1 ? '' : 's'}`;
    body.innerHTML = '';
    if (!rows.length) {
      const empty = document.createElement('div');
      empty.className = 'loading-view';
      empty.innerHTML = '<div class="loading-text">This sheet is empty.</div>';
      body.appendChild(empty);
      return;
    }
    body.appendChild(buildGrid(rows, note));
  }
  book.sheets.forEach((s, i) => {
    const b = document.createElement('button');
    b.className = 'sheet-tab' + (i === 0 ? ' active' : '');
    b.textContent = s.name || `Sheet ${i + 1}`;
    b.addEventListener('click', () => showSheet(i));
    tabs.appendChild(b);
  });
  if (book.sheets.length <= 1) tabs.style.display = 'none';
  showSheet(0);
  state.cleanup = null;
}

function parseDelimited(text, delim, maxRows) {
  const rows = [];
  let row = [];
  let cur = '';
  let quoted = false;
  for (let i = 0; i < text.length; i++) {
    const ch = text[i];
    if (quoted) {
      if (ch === '"') {
        if (text[i + 1] === '"') { cur += '"'; i++; }
        else quoted = false;
      } else cur += ch;
    } else if (ch === '"') {
      quoted = true;
    } else if (ch === delim) {
      row.push(cur); cur = '';
    } else if (ch === '\n') {
      row.push(cur); cur = '';
      rows.push(row); row = [];
      if (rows.length >= maxRows) return rows;
    } else if (ch !== '\r') {
      cur += ch;
    }
  }
  if (cur !== '' || row.length) { row.push(cur); rows.push(row); }
  return rows;
}

/* ------------------------------------------------------------------ */
/* Unknown files                                                       */
/* ------------------------------------------------------------------ */

async function viewUnknown(path, info, seq, stage) {
  let text = null;
  try { text = await invoke('read_text', { path }); } catch {}
  if (seq !== state.seq) return;
  if (text !== null && !looksBinary(text) && text.length > 0) {
    renderText(text, info, path, stage, { editable: false });
    return;
  }
  setTools('');
  const el = document.createElement('div');
  el.className = 'error-view view-enter';
  el.innerHTML = `
    <div class="error-card">
      <div class="error-icon">?</div>
      <div class="error-title">RustiPlay cannot show this file</div>
      <div class="error-msg"></div>
      <div class="error-actions">
        <button class="btn btn-primary" data-act="external">Open with Windows</button>
        <button class="btn btn-ghost" data-act="pick">Open another file</button>
      </div>
    </div>`;
  const ext = info.ext ? `.${info.ext}` : 'this';
  $('.error-msg', el).textContent = `Files of type "${ext}" are not supported yet. You can open the file with the default Windows app instead.`;
  $('[data-act="external"]', el).addEventListener('click', async () => {
    try { await invoke('open_default', { path }); } catch (e) { toast(errText(e), 'error'); }
  });
  $('[data-act="pick"]', el).addEventListener('click', () => pickFile());
  stage.innerHTML = '';
  stage.appendChild(el);
  state.cleanup = null;
}

/* ------------------------------------------------------------------ */
/* Settings (default apps)                                             */
/* ------------------------------------------------------------------ */

function renderAssoc(st) {
  const sum = $('#assocSummary');
  const pill = $('#assocPill');
  const list = $('#assocGroups');
  const makeBtn = $('#makeDefaultBtn');
  const winBtn = $('#openWinDefaultsBtn');
  list.innerHTML = '';
  const desktop = !!(st && st.desktop !== false);
  if (!desktop) {
    sum.textContent = 'Setting the default app works in the RustiPlay desktop app.';
    pill.textContent = 'Desktop only';
    pill.classList.remove('on');
    makeBtn.disabled = true;
    winBtn.disabled = true;
    return;
  }
  makeBtn.disabled = false;
  winBtn.disabled = false;
  const all = !!st.is_default;
  const some = st.ours > 0;
  const prep = !!st.prepared;
  pill.textContent = all ? 'RustiPlay is default' : some ? `${st.ours} of ${st.total} set` : prep ? 'Partly set' : 'Not set';
  pill.classList.toggle('on', all);
  if (all) sum.textContent = `RustiPlay opens all ${st.total} supported file types when you double-click them.`;
  else if (prep) sum.textContent = (some ? `${st.ours} of ${st.total} file types open in RustiPlay. ` : '') + 'Click below to set RustiPlay for the rest. If Windows still asks for a type, pick RustiPlay once and click Always.';
  else if (some) sum.textContent = `${st.ours} of ${st.total} supported file types open in RustiPlay. Click below to make it the default for all of them.`;
  else sum.textContent = 'RustiPlay is not the default app for its file types yet. Click below to make it the default for all of them.';
  makeBtn.textContent = all ? 'Make default again' : 'Make RustiPlay the default';
  (st.groups || []).forEach((g) => {
    const row = document.createElement('div');
    row.className = 'set-group';
    const text = document.createElement('div');
    text.className = 'set-group-text';
    const name = document.createElement('div');
    name.className = 'set-group-name';
    name.textContent = g.label;
    const sub = document.createElement('div');
    sub.className = 'set-group-exts';
    sub.textContent = (g.exts || []).join(', ');
    text.append(name, sub);
    const mark = document.createElement('div');
    mark.className = 'set-group-mark' + (g.is_default ? ' on' : '');
    mark.textContent = g.is_default ? 'Default' : g.total > 1 ? `${g.ours} of ${g.total}` : 'Not default';
    row.append(text, mark);
    list.appendChild(row);
  });
}

async function refreshAssoc() {
  try {
    const st = await invoke('assoc_status');
    state.assoc = st;
    renderAssoc(st);
  } catch (e) {
    $('#assocSummary').textContent = errText(e);
  }
}

let settingsCloseTimer = 0;
function openSettings() {
  clearTimeout(settingsCloseTimer);
  const modal = $('#settingsModal');
  modal.classList.remove('closing');
  modal.hidden = false;
  $('#assocSummary').textContent = 'Checking default apps…';
  $('#assocPill').textContent = '…';
  $('#assocPill').classList.remove('on');
  $('#assocGroups').innerHTML = '';
  refreshAssoc();
}

function closeSettings() {
  const modal = $('#settingsModal');
  if (modal.hidden || modal.classList.contains('closing')) return;
  modal.classList.add('closing');
  clearTimeout(settingsCloseTimer);
  settingsCloseTimer = setTimeout(() => {
    modal.hidden = true;
    modal.classList.remove('closing');
  }, 190);
}

async function makeDefault() {
  const btn = $('#makeDefaultBtn');
  if (btn.disabled || btn.classList.contains('busy')) return;
  btn.classList.add('busy');
  btn.disabled = true;
  btn.textContent = 'Setting default…';
  try {
    const st = await invoke('make_default');
    state.assoc = st;
    renderAssoc(st);
    if (st && st.is_default) {
      toast('RustiPlay is now the default for supported files.', 'ok');
    } else if (st && st.ours > 0) {
      toast(`RustiPlay is now the default for ${st.ours} of ${st.total} file types. For the rest, pick RustiPlay once when Windows asks.`, 'info');
    } else {
      // Last resort: open the Windows page for RustiPlay.
      toast('Windows still needs you to pick RustiPlay. Pick it in the page that opens.', 'info');
      await new Promise((r) => setTimeout(r, 500));
      try { await invoke('open_default_settings'); } catch (e) { toast(errText(e), 'error'); }
    }
  } catch (e) {
    toast(errText(e), 'error');
  } finally {
    btn.classList.remove('busy');
    btn.disabled = !!state.assoc && state.assoc.desktop === false;
  }
}

/* ------------------------------------------------------------------ */
/* Saved settings + first-run default prompt                           */
/* ------------------------------------------------------------------ */

// Small per-user settings file (%LOCALAPPDATA%\RustiPlay\settings.json).
// It keeps the user's choices across app restarts and updates.
const SETTINGS = {
  data: {},
  async load() {
    try {
      const s = await invoke('get_settings');
      this.data = s && typeof s === 'object' && !Array.isArray(s) ? s : {};
    } catch {
      this.data = {};
    }
    return this.data;
  },
  async save(patch) {
    this.data = { ...this.data, ...patch };
    try {
      await invoke('save_settings', { settings: this.data });
    } catch (e) {
      console.warn('Could not save settings', e);
    }
  },
};

const dp = { never: false, busy: false, done: false };

function dpReset() {
  dp.never = false;
  dp.busy = false;
  dp.done = false;
  const never = $('#dpNever');
  never.classList.remove('on');
  never.setAttribute('aria-checked', 'false');
  never.hidden = false;
  $('#dpChips').hidden = false;
  $('#dpOk').hidden = true;
  $('#dpOk').classList.remove('show');
  $('#dpSub').textContent = 'Open your files in RustiPlay when you double-click them in File Explorer. You can change this later in Settings.';
  $('#dpLater').hidden = false;
  $('#dpLater').disabled = false;
  const make = $('#dpMake');
  make.textContent = 'Make RustiPlay default';
  make.disabled = false;
}

function dpOpen() {
  const modal = $('#defaultPrompt');
  if (!modal.hidden) return;
  dpReset();
  modal.classList.remove('closing');
  modal.hidden = false;
  setTimeout(() => { try { $('#dpMake').focus(); } catch {} }, 80);
}

function dpClose() {
  const modal = $('#defaultPrompt');
  if (modal.hidden || modal.classList.contains('closing')) return;
  modal.classList.add('closing');
  setTimeout(() => {
    modal.hidden = true;
    modal.classList.remove('closing');
  }, 190);
}

async function dpDismiss() {
  if (dp.busy) return;
  // Remember the choice when the box is ticked or the app is already default.
  if (dp.done || dp.never) await SETTINGS.save({ defaultPromptDismissed: true });
  dpClose();
}

async function dpMakeDefault() {
  if (dp.busy) return;
  if (dp.done) { await dpDismiss(); return; }
  dp.busy = true;
  const make = $('#dpMake');
  const later = $('#dpLater');
  make.disabled = true;
  later.disabled = true;
  make.textContent = 'Setting default…';
  try {
    const st = await invoke('make_default');
    state.assoc = st;
    if (!$('#settingsModal').hidden) renderAssoc(st);
    if (st && st.is_default) {
      dp.done = true;
      dp.busy = false;
      make.disabled = false;
      make.textContent = 'Done';
      later.hidden = true;
      $('#dpNever').hidden = true;
      $('#dpChips').hidden = true;
      $('#dpSub').textContent = 'PDF files, documents, spreadsheets, photos, videos and music will now open in RustiPlay.';
      const ok = $('#dpOk');
      ok.hidden = false;
      void ok.offsetWidth;
      ok.classList.add('show');
      $('#dpOkText').textContent = 'RustiPlay is now your default app.';
      await SETTINGS.save({ defaultPromptDismissed: true });
      toast('RustiPlay is now the default for supported files.', 'ok');
      setTimeout(() => { try { make.focus(); } catch {} }, 50);
    } else if (st && st.ours > 0) {
      await SETTINGS.save({ defaultPromptDismissed: true });
      toast(`RustiPlay is now the default for ${st.ours} of ${st.total} file types. Pick RustiPlay once when Windows asks for the rest.`, 'info');
      dp.busy = false;
      dpClose();
    } else {
      toast('Windows still needs you to pick RustiPlay. Pick it in the page that opens.', 'info');
      dp.busy = false;
      dpClose();
      await new Promise((r) => setTimeout(r, 450));
      try { await invoke('open_default_settings'); } catch (e) { toast(errText(e), 'error'); }
    }
  } catch (e) {
    dp.busy = false;
    make.disabled = false;
    later.disabled = false;
    make.textContent = 'Make RustiPlay default';
    toast(errText(e), 'error');
  }
}

async function maybeShowDefaultPrompt() {
  try {
    const saved = await SETTINGS.load();
    if (saved.defaultPromptDismissed) return;
    const st = await invoke('assoc_status');
    state.assoc = st;
    if (!st || st.desktop === false) return;
    dpOpen();
  } catch {}
}

/* ------------------------------------------------------------------ */
/* Global wiring                                                       */
/* ------------------------------------------------------------------ */

function closeMenus() {
  $$('.speed-menu').forEach((m) => { m.hidden = true; });
}

/* ------------------------------------------------------------------ */
/* YouTube downloader                                                  */
/* ------------------------------------------------------------------ */

const ytState = { mode: 'video', busy: false, stage: 'start', waitText: '', progressSeen: false, t0: 0, timer: 0 };

function ytStatusHint(st) {
  const el = $('#ytHint');
  if (!el) return;
  if (!st || st.desktop === false) {
    el.textContent = 'YouTube download works in the desktop app (RustiPlay.exe).';
    const btn = $('#ytDownload');
    if (btn) btn.disabled = true;
    return;
  }
  if (!st.ytdlp || !st.ffmpeg) {
    el.textContent = 'First use sets up the downloader and FFmpeg (about 140 MB, one time only). Files save to your Downloads folder.';
  } else {
    el.textContent = 'Ready. Files save to your Downloads folder.';
  }
}

async function refreshYtStatus() {
  const el = $('#ytHint');
  if (!el) return;
  try { ytStatusHint(await invoke('yt_status')); }
  catch (e) { el.textContent = errText(e); }
}

function ytSetBusy(busy) {
  ytState.busy = busy;
  const btn = $('#ytDownload');
  const cancel = $('#ytCancel');
  if (!btn) return;
  btn.disabled = busy;
  btn.textContent = busy ? 'Downloading…' : 'Download';
  if (cancel) {
    cancel.hidden = !busy;
    cancel.disabled = false;
    cancel.textContent = 'Cancel';
  }
  if (!busy) {
    clearInterval(ytState.timer);
    ytState.timer = 0;
    refreshYtStatus();
  }
}

function ytShowError(msg) {
  const box = $('#ytDone');
  box.className = 'yt-done err';
  box.hidden = false;
  box.textContent = msg;
}

function ytShowCancelled() {
  const box = $('#ytDone');
  box.className = 'yt-done';
  box.hidden = false;
  box.textContent = 'Download cancelled.';
}

function ytSetStage(stage, text) {
  ytState.stage = stage;
  if (text) ytState.waitText = text;
  const bar = $('#ytBar');
  if (bar) bar.classList.toggle('indeterminate', !ytState.progressSeen && stage !== 'processing');
  if (text) $('#ytStatus').textContent = text;
}

function ytStartTimer() {
  clearInterval(ytState.timer);
  ytState.t0 = Date.now();
  ytState.stage = 'start';
  ytState.waitText = 'Starting…';
  ytState.progressSeen = false;
  const bar = $('#ytBar');
  if (bar) bar.classList.add('indeterminate');
  ytState.timer = setInterval(() => {
    if (!ytState.busy || ytState.progressSeen) return;
    const sec = Math.floor((Date.now() - ytState.t0) / 1000);
    const el = $('#ytStatus');
    if (el) el.textContent = `${ytState.waitText || 'Working…'}  ·  ${sec}s`;
  }, 250);
}

function ytShowDone(path) {
  const box = $('#ytDone');
  const name = path.split(/[\\/]/).pop() || path;
  box.className = 'yt-done';
  box.hidden = false;
  box.innerHTML = '';
  const tag = document.createElement('span');
  tag.className = 'tag';
  tag.innerHTML = '<svg viewBox="0 0 20 20" width="19" height="19" fill="none"><circle cx="10" cy="10" r="7.4" stroke="currentColor" stroke-width="1.5"/><path d="M6.6 10.2l2.3 2.3 4.5-4.8" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/></svg>';
  const ext = (name.includes('.') ? name.split('.').pop() : '').toLowerCase();
  const kind = EXT[ext] === 'audio' ? 'audio' : EXT[ext] === 'video' ? 'video' : 'unknown';
  const logo = document.createElement('span');
  logo.className = 'yt-logo';
  logo.innerHTML = fileLogo(ext, kind);
  const nameEl = document.createElement('span');
  nameEl.className = 'yt-done-name';
  nameEl.textContent = name;
  nameEl.title = path;
  const play = document.createElement('button');
  play.className = 'btn btn-primary btn-sm';
  play.textContent = 'Play';
  play.addEventListener('click', () => openPath(path));
  const folder = document.createElement('button');
  folder.className = 'btn btn-ghost btn-sm';
  folder.textContent = 'Show in folder';
  folder.addEventListener('click', async () => {
    try { await invoke('show_in_folder', { path }); } catch (e) { toast(errText(e), 'error'); }
  });
  box.append(tag, logo, nameEl, play, folder);
}

function ytResetDownloadArea() {
  if (ytState.busy) return;
  const progress = $('#ytProgress');
  const done = $('#ytDone');
  if (progress) progress.hidden = true;
  if (done) { done.hidden = true; done.innerHTML = ''; done.className = 'yt-done'; }
  const fill = $('#ytFill');
  const percent = $('#ytPercent');
  const status = $('#ytStatus');
  const bar = $('#ytBar');
  if (fill) fill.style.width = '0%';
  if (percent) percent.textContent = '0%';
  if (status) status.textContent = 'Starting…';
  if (bar) bar.classList.add('indeterminate');
  ytState.progressSeen = false;
}

async function ytDownload() {
  if (ytState.busy) return;
  const input = $('#ytUrl');
  const url = input.value.trim();
  if (!url) { toast('Paste a YouTube link first.', 'error'); input.focus(); return; }
  ytSetBusy(true);
  $('#ytDone').hidden = true;
  $('#ytDone').innerHTML = '';
  $('#ytProgress').hidden = false;
  $('#ytFill').style.width = '0%';
  $('#ytPercent').textContent = '0%';
  ytStartTimer();
  try {
    const file = await invoke('youtube_download', { url, mode: ytState.mode });
    $('#ytProgress').hidden = true;
    $('#ytFill').style.width = '0%';
    $('#ytPercent').textContent = '0%';
    $('#ytStatus').textContent = 'Starting…';
    ytShowDone(file);
    toast('Download finished.', 'ok');
  } catch (e) {
    const msg = errText(e);
    $('#ytProgress').hidden = true;
    if (/cancel/i.test(msg)) ytShowCancelled();
    else ytShowError(msg);
  } finally {
    ytSetBusy(false);
  }
}

function bindYt() {
  const openYt = () => setView('yt');
  $('#ytNav').addEventListener('click', openYt);
  $('#railYt').addEventListener('click', openYt);
  $('#ytPaste').addEventListener('click', async () => {
    try {
      const t = (await navigator.clipboard.readText()) || '';
      if (!t.trim()) { toast('The clipboard is empty.', 'error'); return; }
      $('#ytUrl').value = t.trim();
      $('#ytUrl').focus();
    } catch {
      $('#ytUrl').focus();
      toast('Could not read the clipboard. Paste with Ctrl V.', 'error');
    }
  });
  $$('#ytModes .chip-btn').forEach((b) => b.addEventListener('click', () => {
    ytState.mode = b.dataset.mode || 'video';
    $$('#ytModes .chip-btn').forEach((x) => x.classList.toggle('active', x === b));
    ytResetDownloadArea();
  }));
  $('#ytDownload').addEventListener('click', ytDownload);
  $('#ytCancel').addEventListener('click', async () => {
    if (!ytState.busy) return;
    const cancel = $('#ytCancel');
    cancel.disabled = true;
    cancel.textContent = 'Cancelling…';
    ytState.waitText = 'Cancelling…';
    $('#ytStatus').textContent = 'Cancelling…';
    try { await invoke('youtube_cancel'); } catch {}
  });
  $('#ytUrl').addEventListener('keydown', (e) => {
    if (e.key === 'Enter') { e.preventDefault(); ytDownload(); }
  });
  if (IS_TAURI && window.__TAURI__.event && window.__TAURI__.event.listen) {
    window.__TAURI__.event.listen('yt_progress', (ev) => {
      const p = (ev && ev.payload) || {};
      if (!ytState.busy) return;
      if (p.stage === 'setup' || p.stage === 'info') {
        ytSetStage(p.stage, p.text || (p.stage === 'setup' ? 'Setting up the downloader…' : 'Reading video info…'));
        if (p.stage === 'info') {
          ytState.progressSeen = false;
          $('#ytFill').style.width = '0%';
          $('#ytPercent').textContent = '0%';
        }
      } else if (p.stage === 'processing') {
        ytState.progressSeen = true;
        const bar = $('#ytBar');
        if (bar) bar.classList.remove('indeterminate');
        $('#ytFill').style.width = '100%';
        $('#ytPercent').textContent = '100%';
        ytSetStage('processing', p.text || 'Finishing the file…');
      } else if (p.stage === 'download') {
        const pct = Math.max(0, Math.min(100, Number(p.percent) || 0));
        if (pct > 0) {
          ytState.progressSeen = true;
          const bar = $('#ytBar');
          if (bar) bar.classList.remove('indeterminate');
        }
        $('#ytFill').style.width = pct.toFixed(1) + '%';
        $('#ytPercent').textContent = Math.round(pct) + '%';
        if (p.text) ytSetStage('download', p.text);
      }
    }).catch(() => {});
  }
}

function bindStatic() {
  $('#openBtn').addEventListener('click', () => pickFile());
  $('#railOpen').addEventListener('click', () => pickFile());
  $('#homeNav').addEventListener('click', () => goHome());
  $('#railHome').addEventListener('click', () => goHome());
  $('#newTextBtn').addEventListener('click', startNewText);
  $('#sideToggle').addEventListener('click', cycleSide);
  $('#settingsBtn').addEventListener('click', openSettings);
  $('#railSettings').addEventListener('click', openSettings);
  bindYt();
  $('#settingsClose').addEventListener('click', closeSettings);
  $('#settingsModal').addEventListener('pointerdown', (e) => {
    if (e.target === e.currentTarget) closeSettings();
  });
  $('#makeDefaultBtn').addEventListener('click', makeDefault);
  $('#openWinDefaultsBtn').addEventListener('click', async () => {
    try { await invoke('open_default_settings'); } catch (e) { toast(errText(e), 'error'); }
  });
  $('#dpNever').addEventListener('click', () => {
    if (dp.busy || dp.done) return;
    dp.never = !dp.never;
    $('#dpNever').classList.toggle('on', dp.never);
    $('#dpNever').setAttribute('aria-checked', dp.never ? 'true' : 'false');
  });
  $('#dpLater').addEventListener('click', dpDismiss);
  $('#dpMake').addEventListener('click', dpMakeDefault);
  $('#defaultPrompt').addEventListener('pointerdown', (e) => {
    if (e.target === e.currentTarget) dpDismiss();
  });
  $('#closeFileBtn').addEventListener('click', () => goHome());
  $('#prevBtn').addEventListener('click', () => { if (NAV.prev.path) openPath(NAV.prev.path); });
  $('#nextBtn').addEventListener('click', () => { if (NAV.next.path) openPath(NAV.next.path); });
  $('#revealBtn').addEventListener('click', async () => {
    if (!state.current) return;
    try { await invoke('show_in_folder', { path: state.current.path }); }
    catch (e) { toast(errText(e), 'error'); }
  });
  $$('#cards .card').forEach((card) => {
    card.addEventListener('click', () => pickFile(card.dataset.kind));
  });

  // Window controls
  if (win) {
    $('#winMin').addEventListener('click', () => win.minimize());
    $('#winMax').addEventListener('click', () => win.toggleMaximize());
    $('#winClose').addEventListener('click', async () => {
      if (state.dirty && !(await confirmDiscard())) return;
      win.close();
    });
  } else {
    $('.win-controls').style.display = 'none';
  }

  // Close open menus on outside click
  document.addEventListener('pointerdown', (e) => {
    if (!e.target.closest('.speed-wrap')) closeMenus();
  }, true);

  // Global shortcuts
  document.addEventListener('keydown', (e) => {
    if ((e.ctrlKey || e.metaKey) && !e.altKey && (e.key === 's' || e.key === 'S')) {
      if (state.saveText) { e.preventDefault(); state.saveText(e.shiftKey); }
      return;
    }
    if ((e.ctrlKey || e.metaKey) && !e.shiftKey && !e.altKey && (e.key === 'o' || e.key === 'O')) {
      e.preventDefault();
      pickFile();
      return;
    }
    if ((e.ctrlKey || e.metaKey) && !e.shiftKey && !e.altKey && (e.key === 'b' || e.key === 'B')) {
      e.preventDefault();
      cycleSide();
      return;
    }
    if ((e.ctrlKey || e.metaKey) && !e.shiftKey && !e.altKey && e.key === ',') {
      e.preventDefault();
      openSettings();
      return;
    }
    if (e.key === 'Escape') {
      const openMenu = $$('.speed-menu').some((m) => !m.hidden);
      if (openMenu) { closeMenus(); return; }
      if (!$('#defaultPrompt').hidden) { dpDismiss(); return; }
      if (!$('#settingsModal').hidden) { closeSettings(); return; }
      if (document.fullscreenElement) return;
      const tag = (e.target && e.target.tagName) || '';
      if (tag === 'INPUT') return;
      if (state.view === 'viewer') { goHome(); return; }
    }
    if (state.keyHandler) state.keyHandler(e);
  });

  // File drag and drop from the OS (Tauri event)
  if (win && win.onDragDropEvent) {
    const overlay = $('#dropOverlay');
    let hideTimer = 0;
    const showOverlay = (on) => {
      clearTimeout(hideTimer);
      overlay.hidden = !on;
    };
    win.onDragDropEvent((event) => {
      const p = event.payload || {};
      if (p.type === 'enter' || p.type === 'over') {
        showOverlay(true);
      } else if (p.type === 'drop') {
        showOverlay(false);
        if (p.paths && p.paths.length) openPath(p.paths[0]);
      } else {
        hideTimer = setTimeout(() => showOverlay(false), 60);
      }
    }).catch(() => {});
  }
}

async function init() {
  applySide(getSideMode(), false);
  bindStatic();
  // Let the Rust side show the window as soon as the UI is ready.
  invoke('app_ready').catch(() => {});
  refreshYtStatus();
  try {
    const path = await invoke('initial_file');
    if (path) openPath(path);
  } catch {}
  // First run: ask the user to make RustiPlay the default app.
  maybeShowDefaultPrompt();
}

init();
