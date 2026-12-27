// Home screen: pick a cat, then launch it
import { sitArt } from './CatArt.js';
import { STYLES, STYLE_KEY, paint } from './styles-cats.js';

// One cat on show at a time; the arrows slide between them
const list = document.getElementById('cats');
const keys = Object.keys(STYLES);
for (const style of Object.values(STYLES)) {
  const slide = document.createElement('div');
  slide.className = 'slide';
  slide.innerHTML = paint(sitArt, style) + `<span>${style.name}</span>`;
  slide.querySelector('[id="sit-bubble"]')?.remove();
  list.appendChild(slide);
}

let current = Math.max(0, keys.indexOf(localStorage.getItem(STYLE_KEY)));
function show(index) {
  current = (index + keys.length) % keys.length;
  list.style.transform = `translateX(-${current * 260}px)`;
  localStorage.setItem(STYLE_KEY, keys[current]);
}
show(current);
document.getElementById('prev').addEventListener('click', () => show(current - 1));
document.getElementById('next').addEventListener('click', () => show(current + 1));
window.addEventListener('keydown', (e) => {
  if (e.key === 'ArrowLeft') show(current - 1);
  if (e.key === 'ArrowRight') show(current + 1);
});

// Show the reason on screen if launching fails
const launch = document.getElementById('launch');
const status = document.createElement('p');
status.style.color = '#C0392B';
launch.after(status);

launch.addEventListener('click', async () => {
  status.textContent = 'Launching...';
  try {
    const invoke = window.__TAURI__?.core?.invoke;
    if (!invoke) throw 'Tauri API is off: set "withGlobalTauri": true in tauri.conf.json';
    await invoke('launch_pet');
    status.textContent = '';
  } catch (err) {
    console.error(err);
    status.textContent = `Could not launch: ${err}`;
  }
});

// Permission switches, saved and checked by the Rust side
const core = window.__TAURI__?.core;
const boxes = document.querySelectorAll('[data-permission]');
core?.invoke('get_permissions').then((allowed) => {
  boxes.forEach((box) => { box.checked = allowed.includes(box.dataset.permission); });
}).catch(console.error);
boxes.forEach((box) => box.addEventListener('change', () => {
  core?.invoke('set_permission', { name: box.dataset.permission, allowed: box.checked })
    .catch((err) => { box.checked = !box.checked; status.textContent = String(err); });
}));