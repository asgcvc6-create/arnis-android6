// Android port: platform class and text direction.
//
// A plain (non-module) script loaded first in the <head> of index.html and of maps.html, so
// the classes are on <html> before the first paint:
//   is-android  the page runs in the Android WebView (mobile.css hides desktop-only parts)
//   is-rtl      the shown language is written right to left (rtl.css mirrors the layout)
// and dir / lang on <html> follow the language the window shows.
//
// main.js calls window.arnisApplyDirection() again whenever a localization is applied, so
// picking another language in the settings flips the layout without a restart.
(function () {
  'use strict';
  var root = document.documentElement;

  if (/Android/i.test(navigator.userAgent || '')) root.classList.add('is-android');

  var RTL = ['ar', 'he', 'fa', 'ur'];

  // The language the window shows: the saved choice, else the browser's. Same rule as
  // getLocalization() in main.js, which also falls back to the browser language.
  function currentLanguage() {
    var saved = null;
    try { saved = window.localStorage.getItem('arnis-language'); } catch (e) { /* no storage */ }
    return (saved || navigator.language || 'en').split('-')[0].toLowerCase();
  }

  function applyDirection(code) {
    var base = (code || currentLanguage()).split('-')[0].toLowerCase();
    var rtl = RTL.indexOf(base) !== -1;
    root.setAttribute('dir', rtl ? 'rtl' : 'ltr');
    root.setAttribute('lang', base === 'ua' ? 'uk' : base);
    root.classList.toggle('is-rtl', rtl);

    // The map page is a frame of the same origin: keep it in step.
    var frames = document.getElementsByTagName('iframe');
    for (var i = 0; i < frames.length; i++) {
      try {
        var w = frames[i].contentWindow;
        if (w && typeof w.arnisApplyDirection === 'function' && w !== window) w.arnisApplyDirection(base);
      } catch (e) { /* not ours, or not loaded yet: it reads the saved language itself */ }
    }
  }

  window.arnisApplyDirection = applyDirection;
  applyDirection();
})();

// Settings on a phone: the section tabs scroll sideways, so the active one is kept in view as
// the page scrolls (the settings code only toggles its "active" class).
document.addEventListener('DOMContentLoaded', function () {
  var nav = document.querySelector('.settings-nav');
  if (!nav || typeof MutationObserver === 'undefined') return;
  new MutationObserver(function () {
    var active = nav.querySelector('.settings-nav-item.active');
    if (!active || nav.scrollWidth <= nav.clientWidth) return;
    var target = active.offsetLeft - (nav.clientWidth - active.offsetWidth) / 2;
    if (Math.abs(nav.scrollLeft - target) > 4) nav.scrollTo({ left: target, behavior: 'smooth' });
  }).observe(nav, { attributes: true, subtree: true, attributeFilter: ['class'] });
});
