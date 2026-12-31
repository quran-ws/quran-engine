// The code beside each scene. Every line comes from the tested files under snippets/
// (build.py writes them into snippets.js). Only the mushaf and the page number change to
// those on the screen.
(function () {
  'use strict';
  const { state, set, on, t, el, pad } = window.SITE;
  window.SCENES = window.SCENES || {};
  const PLATFORMS = [
    { id: 'web', name: 'Web', install: 'npm install @quran.ws/engine' },
    { id: 'rn', name: 'React Native', install: 'npm install @quran.ws/qvp-react-native' },
    { id: 'flutter', name: 'Flutter', install: 'flutter pub add qvp_flutter' },
    { id: 'android', name: 'Android', install: 'implementation("ws.quran:qvp-android:1.0.0")' },
    { id: 'ios', name: 'iOS', install: '.package(url: "https://github.com/quran-ws/quran-engine.git", from: "1.0.0")' },
  ];
  const fit = (code, n) => code.replace(/hafs-kfgqpc-14(05|41)/g, `hafs-kfgqpc-${state.mushaf}`).replace(/042/g, pad(n));
  const snippet = (platform, name) => window.SNIPPETS[platform]?.[name];

  function paint(box, code) {
    box.textContent = '';
    for (const part of code.split(/(\/\/(?![^'"\n]*['"]).*$|'[^'\n]*'|"[^"\n]*"|`[^`\n]*`|\b(?:import|from|const|let|val|final|await|async|export|function|return|if|try|in)\b)/m)) {
      if (!part) continue;
      const cls = part.startsWith('//') ? 'tok-c' : /^['"`]/.test(part) ? 'tok-s' : /^(import|from|const|let|val|final|await|async|export|function|return|if|try|in)$/.test(part) ? 'tok-k' : '';
      box.append(cls ? el('span', cls, part) : part);
    }
  }
  function copyButton(text) {
    const b = el('button', 'copy', t('copy')); b.type = 'button';
    b.onclick = async () => {
      try { await navigator.clipboard.writeText(text()); }
      catch { const a = el('textarea'); a.value = text(); document.body.append(a); a.select(); document.execCommand('copy'); a.remove(); }
      b.textContent = t('copied'); setTimeout(() => { b.textContent = t('copy'); }, 1400);
    };
    return b;
  }
  function codebox(text) {
    const box = el('div', 'codebox'), pre = el('pre'), code = el('code');
    pre.dir = 'ltr'; pre.tabIndex = 0; paint(code, text); pre.append(code);
    box.append(copyButton(() => text), pre);
    return box;
  }
  function choose(id) { set('platform', id); }
  // platform tabs: arrows move between them, as tabs do
  function tabs() {
    const box = el('div', 'tabs'); box.setAttribute('role', 'tablist'); box.setAttribute('aria-label', t('platform')); box.dir = 'ltr';
    for (const p of PLATFORMS) {
      const b = el('button', '', p.name); b.type = 'button'; b.setAttribute('role', 'tab'); b.dataset.p = p.id;
      const sel = p.id === state.platform; b.setAttribute('aria-selected', String(sel)); b.tabIndex = sel ? 0 : -1;
      b.onclick = () => choose(p.id);
      box.append(b);
    }
    box.addEventListener('keydown', e => {
      const d = { ArrowRight: 1, ArrowLeft: -1 }[e.key]; if (!d) return;
      e.preventDefault();
      const i = PLATFORMS.findIndex(p => p.id === state.platform), next = PLATFORMS[(i + d + PLATFORMS.length) % PLATFORMS.length].id, host = box.parentElement;
      choose(next); host.querySelector(`[data-p=${next}]`).focus();
    });
    return box;
  }
  // A panel of a scene. `main` is the snippet that shows first and `more` the ones behind a
  // control, each as [region, title key]. A platform without a region shows its shortest page
  // and says so in one line.
  function panel(box, { main = 'readme', more = [['page', 'full']], page = () => 42, note = null } = {}) {
    const open = new Set();
    const draw = () => {
      const had = box.contains(document.activeElement) && document.activeElement.dataset.p;
      box.textContent = '';
      const p = state.platform, n = page();
      box.append(tabs());
      if (!snippet(p, main)) box.append(el('p', 'note', t('noSnippet')));
      box.append(codebox(fit(snippet(p, main) || snippet(p, 'readme'), n)));
      for (const [region, title] of more) {
        const code = snippet(p, region); if (!code) continue;
        const d = el('details'); d.append(el('summary', '', t(title)), codebox(fit(code, n)));
        d.open = open.has(region); d.ontoggle = () => { if (d.open) open.add(region); else open.delete(region); };
        box.append(d);
      }
      if (note) box.append(el('p', 'note', t(note)));
      if (had) box.querySelector(`[data-p=${had}]`).focus();
    };
    draw(); on('platform', draw); on('mushaf', draw); on('lang', draw);
    return draw;
  }
  window.CODE = { PLATFORMS, panel, paint, copyButton };
})();
