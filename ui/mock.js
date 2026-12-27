// Browser-only fallback. The desktop app uses the real Tauri backend.
// This lets the UI run in a normal browser (preview / testing) without Tauri.
(function () {
  if (window.__TAURI__) return;

  const files = new Map(); // pseudo path -> { file, url }

  function keyFor(file) {
    return 'browser://' + Math.random().toString(36).slice(2) + '/' + file.name;
  }

  function kindToAccept(kind) {
    switch (kind) {
      case 'pdf': return '.pdf';
      case 'image': return 'image/*';
      case 'video': return 'video/*';
      case 'audio': return 'audio/*';
      case 'sheet': return '.csv,.tsv,.xlsx,.xls';
      case 'doc': return '.txt,.md,.rtf,.docx,.doc';
      default: return '';
    }
  }

  window.__MOCK_SRC__ = function (path) {
    const f = files.get(path);
    return f ? f.url : path;
  };

  window.__MOCK_PICK__ = function (kind) {
    return new Promise(function (resolve) {
      const input = document.createElement('input');
      input.type = 'file';
      if (kind) input.accept = kindToAccept(kind);
      input.onchange = function () {
        const f = input.files && input.files[0];
        if (!f) return resolve(null);
        const key = keyFor(f);
        files.set(key, { file: f, url: URL.createObjectURL(f) });
        resolve(key);
      };
      input.click();
    });
  };

  // Test helper for the browser preview: registers an in-memory file and returns its pseudo path.
  window.__MOCK_ADD__ = function (name, content, type) {
    const file = new File([content], name, { type: type || '', lastModified: Date.now() });
    const key = keyFor(file);
    files.set(key, { file: file, url: URL.createObjectURL(file) });
    return key;
  };

  window.__MOCK_INVOKE__ = async function (cmd, args) {
    args = args || {};
    if (cmd === 'pick_file') return window.__MOCK_PICK__(args.kind);
    if (cmd === 'app_ready' || cmd === 'show_in_folder' || cmd === 'open_default' || cmd === 'next_media' || cmd === 'prev_media') return null;
    if (cmd === 'open_default_settings') return null;
    if (cmd === 'assoc_status' || cmd === 'make_default') {
      return { desktop: false, registered: false, is_default: false, ours: 0, total: 0, groups: [] };
    }
    if (cmd === 'get_settings') {
      try {
        const raw = localStorage.getItem('rustiplay.mock.settings');
        const obj = raw ? JSON.parse(raw) : {};
        return obj && typeof obj === 'object' ? obj : {};
      } catch { return {}; }
    }
    if (cmd === 'save_settings') {
      try { localStorage.setItem('rustiplay.mock.settings', JSON.stringify(args.settings || {})); } catch {}
      return null;
    }
    if (cmd === 'initial_file') return null;
    if (cmd === 'yt_status') return { desktop: false, ytdlp: false, ffmpeg: false };
    if (cmd === 'youtube_download') throw new Error('YouTube download works in the desktop app (RustiPlay.exe).');
    if (cmd === 'youtube_cancel') return null;
    if (cmd === 'save_text_as') return null;
    if (cmd === 'save_text') {
      const e0 = files.get(args.path);
      if (!e0) throw new Error('Browser preview: file is not available.');
      e0.file = new File([args.content], e0.file.name, { type: e0.file.type || 'text/plain', lastModified: Date.now() });
      e0.url = URL.createObjectURL(e0.file);
      return null;
    }
    const entry = files.get(args.path);
    if (!entry) throw new Error('Browser preview: file is not available.');
    const f = entry.file;
    if (cmd === 'file_info') {
      const ext = (f.name.split('.').pop() || '').toLowerCase();
      return {
        name: f.name,
        size: f.size,
        ext: f.name.indexOf('.') >= 0 ? ext : '',
        dir: 'Browser preview',
        modified: Math.floor((f.lastModified || Date.now()) / 1000),
      };
    }
    if (cmd === 'read_text') return await f.text();
    if (cmd === 'read_document') throw new Error('Office documents need the desktop app (RustiPlay.exe).');
    if (cmd === 'read_sheet') throw new Error('Spreadsheets need the desktop app (RustiPlay.exe).');
    if (cmd === 'convert_media') throw new Error('Format conversion needs the desktop app (RustiPlay.exe) and FFmpeg.');
    return null;
  };

  // HTML5 drag and drop for the browser preview.
  document.addEventListener('dragover', function (e) { e.preventDefault(); });
  document.addEventListener('drop', function (e) {
    e.preventDefault();
    const f = e.dataTransfer && e.dataTransfer.files && e.dataTransfer.files[0];
    if (!f) return;
    const key = keyFor(f);
    files.set(key, { file: f, url: URL.createObjectURL(f) });
    if (window.__openPath) window.__openPath(key);
  });
})();
