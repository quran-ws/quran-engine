// The code beside each scene. Every line comes from the tested files under snippets/
// (build.py writes them into snippets.js). Only the mushaf and the page number change to
// those on the screen.
(function () {
  'use strict';
  const { t, el } = window.SITE;
  window.SCENES = window.SCENES || {};
  const PLATFORMS = [
    { id: 'web', name: 'Web', install: 'npm install @quran.ws/engine' },
    { id: 'rn', name: 'React Native', install: 'npm install @quran.ws/qvp-react-native' },
    { id: 'flutter', name: 'Flutter', install: 'flutter pub add qvp_flutter' },
    { id: 'android', name: 'Android', install: 'implementation("ws.quran:qvp-android:1.0.2")' },
    { id: 'ios', name: 'iOS', install: '.package(url: "https://github.com/quran-ws/quran-engine.git", from: "1.0.2")' },
  ];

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
  window.CODE = { PLATFORMS, paint, copyButton };
})();
