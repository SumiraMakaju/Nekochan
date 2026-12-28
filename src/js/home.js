// Home screen: pick a cat, launch it, and choose what it may do
import { sitArt } from './CatArt.js';
import { STYLES, STYLE_KEY, paint } from './styles-cats.js';

const $ = (id) => document.getElementById(id);
const core = window.__TAURI__?.core;
const status = document.createElement('p');
status.style.color = '#C0392B';
$('launch').after(status);

// One cat at a time. The index wraps round, so the carousel never ends
const keys = Object.keys(STYLES);
let current = Math.max(0, keys.indexOf(localStorage.getItem(STYLE_KEY)));
function show(step = 0) {
  current = (current + step + keys.length) % keys.length;
  const style = STYLES[keys[current]];
  const slide = document.createElement('div');
  slide.className = 'slide' + (step ? (step > 0 ? ' from-right' : ' from-left') : '');
  slide.innerHTML = paint(sitArt, style) + `<span>${style.name}</span>`;
  slide.querySelector('[id="sit-bubble"]')?.remove();
  $('stage').replaceChildren(slide);
  localStorage.setItem(STYLE_KEY, keys[current]);
}
show();
$('prev').addEventListener('click', () => show(-1));
$('next').addEventListener('click', () => show(1));
window.addEventListener('keydown', (e) => {
  if (e.key === 'ArrowLeft') show(-1);
  if (e.key === 'ArrowRight') show(1);
});

$('launch').addEventListener('click', async () => {
  status.textContent = '';
  try {
    await core.invoke('launch_pet');
  } catch (err) {
    status.textContent = `Could not launch: ${err}`;
  }
});

document.querySelectorAll('[data-view]').forEach((button) => button.addEventListener('click', () => {
  document.querySelectorAll('section').forEach((page) => { page.hidden = page.id !== button.dataset.view; });
  window.scrollTo(0, 0);
}));

// One switch per permission. Rust saves them and checks them
const SWITCHES = {
  'desktop-list': [['desktop', 'Arrange desktop icons']],
  'app-list': [
    ['app:chrome', 'Chrome'], ['app:msedge', 'Edge'], ['app:code', 'VS Code'],
    ['app:spotify:', 'Spotify'], ['app:notepad', 'Notepad'], ['app:calc', 'Calculator'],
    ['app:mspaint', 'Paint'], ['app:ms-settings:', 'Settings'], ['app:ms-clock:', 'Clock'],
  ],
};
const allowed = (await core?.invoke('get_permissions').catch(() => [])) || [];
for (const [list, items] of Object.entries(SWITCHES)) {
  for (const [name, label] of items) {
    const row = document.createElement('li');
    row.innerHTML = `<span>${label}</span><input type="checkbox" aria-label="${label}">`;
    const box = row.querySelector('input');
    box.checked = allowed.includes(name);
    box.addEventListener('change', () => {
      core?.invoke('set_permission', { name, allowed: box.checked }).catch(() => { box.checked = !box.checked; });
    });
    $(list).appendChild(row);
  }
}