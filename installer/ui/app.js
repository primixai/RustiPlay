/* RustiPlay Setup frontend */

const IS_TAURI = !!window.__TAURI__;
const invoke = IS_TAURI ? window.__TAURI__.core.invoke : async () => { throw new Error('Run this installer in the desktop app.'); };
const win = IS_TAURI ? window.__TAURI__.window.getCurrentWindow() : null;

const $ = (s) => document.querySelector(s);
const VIEWS = ['installView', 'progressView', 'doneView', 'errorView', 'removeView', 'removedView'];

const state = {
  info: null,
  desktop: true,
  startmenu: true,
  busy: false,
  mode: 'install',
  installedExe: '',
};

function show(id) {
  for (const v of VIEWS) $('#' + v).hidden = v !== id;
}

function errText(e) {
  if (!e) return 'Something went wrong.';
  if (typeof e === 'string') return e;
  return e.message || String(e);
}

function fmtSize(mb) {
  const n = parseInt(mb, 10);
  if (!n) return '';
  return `About ${n} MB`;
}

function setBusy(busy) {
  state.busy = busy;
  const close = $('#winClose');
  if (close) close.disabled = busy;
  for (const id of ['installBtn', 'browseBtn', 'cancelBtn', 'optDesktop', 'optStart']) {
    const el = $('#' + id);
    if (el) el.disabled = busy;
  }
  const dir = $('#dirInput');
  if (dir) dir.disabled = busy;
}

function setProgress(p) {
  const pct = Math.max(0, Math.min(100, Number(p && p.percent) || 0));
  const rounded = Math.round(pct);
  $('#progFill').style.width = pct + '%';
  $('#progPct').textContent = rounded + '%';
  $('#progBar').setAttribute('aria-valuenow', String(rounded));
  if (p && p.text) $('#progText').textContent = p.text;
}

function setProgressTitle(install) {
  $('#progTitle').textContent = install ? 'Installing RustiPlay' : 'Removing RustiPlay';
}

function toggleOpt(btn, key) {
  if (!btn || state.busy) return;
  state[key] = !state[key];
  btn.classList.toggle('on', state[key]);
  btn.setAttribute('aria-checked', state[key] ? 'true' : 'false');
}

function showError(e, title) {
  state.mode = 'error';
  $('#errTitle').textContent = title || 'Could not install RustiPlay';
  $('#errText').textContent = errText(e);
  $('#errBack').hidden = false;
  const log = state.info && state.info.log_file;
  $('#errLog').textContent = log ? `Details: ${log}` : '';
  $('#errLog').hidden = !log;
  show('errorView');
}

async function browse() {
  if (state.busy) return;
  try {
    const picked = await invoke('pick_folder', { current: $('#dirInput').value });
    if (picked) $('#dirInput').value = picked;
  } catch (e) {
    showError(e);
  }
}

async function startInstall() {
  if (state.busy) return;
  const dir = $('#dirInput').value.trim();
  if (!dir) {
    $('#dirInput').focus();
    $('#footMeta').textContent = 'Choose an install folder first.';
    return;
  }
  state.mode = 'install';
  setBusy(true);
  setProgressTitle(true);
  setProgress({ percent: 0, text: 'Preparing…' });
  show('progressView');
  try {
    const exe = await invoke('install', { dir, desktop: state.desktop, startmenu: state.startmenu });
    state.installedExe = exe;
    state.mode = 'done';
    $('#donePath').textContent = exe;
    $('#donePath').title = exe;
    show('doneView');
  } catch (e) {
    showError(e, 'Could not install RustiPlay');
  } finally {
    setBusy(false);
  }
}

async function startRemove() {
  if (state.busy) return;
  setBusy(true);
  setProgressTitle(false);
  setProgress({ percent: 0, text: 'Preparing…' });
  show('progressView');
  try {
    await invoke('uninstall');
    state.mode = 'removed';
    show('removedView');
    // Close at once so the helper can delete the uninstaller file and folder.
    setTimeout(async () => {
      try {
        await invoke('quit_app');
      } catch {
        if (win) win.close();
      }
    }, 400);
  } catch (e) {
    showError(e, 'Could not remove RustiPlay');
  } finally {
    setBusy(false);
  }
}

async function quit() {
  if (state.busy) return;
  try {
    await invoke('quit_app');
  } catch {
    if (win) win.close();
  }
}

async function openApp() {
  try {
    await invoke('launch_app', { exe: state.installedExe });
    await quit();
  } catch (e) {
    showError(e, 'Could not open RustiPlay');
  }
}

function bind() {
  $('#winMin').addEventListener('click', () => { if (win) win.minimize(); });
  $('#winClose').addEventListener('click', () => quit());

  $('#browseBtn').addEventListener('click', browse);
  $('#optDesktop').addEventListener('click', () => toggleOpt($('#optDesktop'), 'desktop'));
  $('#optStart').addEventListener('click', () => toggleOpt($('#optStart'), 'startmenu'));
  $('#installBtn').addEventListener('click', startInstall);
  $('#cancelBtn').addEventListener('click', quit);
  $('#dirInput').addEventListener('keydown', (e) => { if (e.key === 'Enter') startInstall(); });

  $('#doneOpen').addEventListener('click', openApp);
  $('#doneClose').addEventListener('click', quit);

  $('#errBack').addEventListener('click', () => {
    if (state.mode === 'uninstall') show('removeView');
    else {
      state.mode = 'install';
      show('installView');
    }
  });
  $('#errClose').addEventListener('click', quit);

  $('#removeCancel').addEventListener('click', quit);
  $('#removeBtn').addEventListener('click', startRemove);
  $('#removedClose').addEventListener('click', quit);
}

async function init() {
  bind();
  if (IS_TAURI) {
    window.__TAURI__.event.listen('setup_progress', (e) => setProgress(e.payload));
  }
  try {
    const info = await invoke('quick_info');
    state.info = info;
    if (info.mode === 'uninstall') {
      state.mode = 'uninstall';
      $('#removePath').textContent = info.install_dir;
      $('#removePath').title = info.install_dir;
      show('removeView');
    } else if (!info.payload_ok) {
      state.mode = 'fatal';
      $('#errTitle').textContent = 'This setup file cannot be used';
      $('#errText').textContent = info.payload_error || 'The setup file is not complete.';
      $('#errLog').hidden = true;
      $('#errBack').hidden = true;
      show('errorView');
    } else {
      state.mode = 'install';
      $('#dirInput').value = info.default_dir;
      $('#subLine').textContent = `Version ${info.version}. For this user only. No admin rights needed.`;
      const parts = [];
      const size = fmtSize(info.size_mb);
      if (size) parts.push(size);
      if (info.has_tools) parts.push('YouTube tools included');
      $('#footMeta').textContent = parts.join(' · ');
      show('installView');
      $('#installBtn').focus();
    }
  } catch (e) {
    state.mode = 'fatal';
    $('#errTitle').textContent = 'This setup file cannot be used';
    $('#errText').textContent = errText(e);
    $('#errLog').hidden = true;
    $('#errBack').hidden = true;
    show('errorView');
  }
}

init();
