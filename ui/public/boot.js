// Runs before the page paints: applies the saved theme (or Windows' theme) so there is never a flash
// of the wrong colors.
(function () {
  var t = localStorage.getItem('theme') || 'system';
  var dark = t === 'dark' || (t === 'system' && matchMedia('(prefers-color-scheme: dark)').matches);
  document.documentElement.classList.toggle('dark', dark);
})();
