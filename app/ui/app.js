// FoxLocker window. Values reach this page only when the person asks to see
// one; copying is done by the Rust side, straight to the clipboard.

const TAURI = window.__TAURI__;
const invoke = TAURI ? TAURI.core.invoke : MOCK;
const $app = document.getElementById('app');
const $sheet = document.getElementById('sheet-root');
const $toasts = document.getElementById('toasts');

const S = {
  boot: null,
  items: [],
  folders: [],
  addingFolder: false,
  renamingFolder: false,
  group: '*',
  kind: '*',
  query: '',
  selected: null,
  revealed: null, // { name, value }
  viewing: false, // narrow layout: detail is on screen
  sheet: null,
  pendingDelete: null,
  lastActive: Date.now(),
};

const esc = (s) => String(s ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
const fold = (s) => String(s).normalize('NFD').replace(/[̀-ͯ]/g, '').toLowerCase();
const cfg = () => S.boot.config;

// ---- small helpers -------------------------------------------------------

const AVATARS = [['var(--tile)', 'var(--ink-2)']];
// ---- brand marks ----------------------------------------------------------
// Picked from what the entry already says (website, title, script name) out
// of the set shipped with the app. Nothing is fetched.
const BRAND_STOP = new Set(('api key keys token tokens secret url uri host user usuario admin mail email password senha base data client service '
  + 'test teste prod login conta account access acesso public private main name path port code auth web app apps site www dash console panel painel '
  + 'com net org gov edu br io co dev cloud online store tech info me ai us uk pt my id db sso docs portal').split(' '));
const BRAND_HOSTS = { 'mail.google.com': 'gmail', 'drive.google.com': 'googledrive', 'console.cloud.google.com': 'googlecloud', 'business.facebook.com': 'meta' };
const BRAND_SHORT = new Set(['n8n', 'git', 'npm', 'x']);
const brandCache = new Map();

function brandWord(word, min = 3) {
  const w = word.toLowerCase().replace(/[^a-z0-9]/g, '');
  return (w.length >= min || BRAND_SHORT.has(w)) && !BRAND_STOP.has(w) && Object.hasOwn(BRANDS, w) ? w : null;
}

function brandOf(item) {
  const cacheKey = `${item.name}|${item.url}|${item.title}`;
  if (brandCache.has(cacheKey)) return brandCache.get(cacheKey);
  let slug = null;
  if (item.url) {
    const host = item.url.replace(/^[a-z]+:\/\//i, '').split(/[/?#:]/)[0].toLowerCase();
    slug = BRAND_HOSTS[host] || null;
    const labels = host.split('.');
    for (let i = labels.length - 1; i >= 0 && !slug; i--) slug = brandWord(labels[i]);
  }
  if (!slug && item.title && item.title !== item.name) {
    slug = brandWord(fold(item.title));
    for (const word of fold(item.title).split(/[^a-z0-9]+/)) {
      if (slug) break;
      slug = brandWord(word, 4);
    }
  }
  if (!slug) {
    const tokens = item.name.toLowerCase().split('_').filter(Boolean);
    for (let n = Math.min(3, tokens.length); n >= 2 && !slug; n--) slug = brandWord(tokens.slice(0, n).join(''), 6);
    for (const token of tokens) {
      if (slug) break;
      slug = brandWord(token, 4);
    }
  }
  brandCache.set(cacheKey, slug);
  return slug;
}

function brandAvatar(slug, big) {
  if (!document.getElementById('b-' + slug)) {
    const ns = 'http://www.w3.org/2000/svg';
    const symbol = document.createElementNS(ns, 'symbol');
    symbol.id = 'b-' + slug;
    symbol.setAttribute('viewBox', '0 0 24 24');
    const path = document.createElementNS(ns, 'path');
    path.setAttribute('d', BRANDS[slug].slice(6));
    symbol.appendChild(path);
    document.getElementById('brandsprite').appendChild(symbol);
    // Many marks sit off the middle of their 24-unit box. Frame each one by what
    // is actually drawn, so it lands in the centre of the tile.
    const probe = document.createElementNS(ns, 'svg');
    probe.setAttribute('style', 'position:absolute;width:24px;height:24px;visibility:hidden');
    const drawn = path.cloneNode();
    probe.appendChild(drawn);
    document.body.appendChild(probe);
    const box = drawn.getBBox();
    probe.remove();
    if (box.width > 0 && box.height > 0) {
      const side = Math.max(box.width, box.height, 18);
      symbol.setAttribute('viewBox', `${box.x + box.width / 2 - side / 2} ${box.y + box.height / 2 - side / 2} ${side} ${side}`);
    }
  }
  const hex = BRANDS[slug].slice(0, 6);
  const [r, g, b] = [0, 2, 4].map((i) => parseInt(hex.slice(i, i + 2), 16));
  const ink = (0.299 * r + 0.587 * g + 0.114 * b) / 255 > 0.62 ? '#0c0c0d' : '#ffffff';
  return `<span class="avatar branded${big ? ' big' : ''}" style="--av-bg:#${hex};--av-ink:${ink}"><svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><use href="#b-${slug}"/></svg></span>`;
}

function avatar(item, big) {
  const brand = brandOf(item);
  if (brand) return brandAvatar(brand, big);
  const label = item.title || item.name;
  let h = 0;
  for (const ch of item.name) h = (h * 31 + ch.charCodeAt(0)) >>> 0;
  const [bg, ink] = AVATARS[h % AVATARS.length];
  const words = label.replace(/[^\p{L}\p{N} ]/gu, ' ').trim().split(/\s+/);
  const initials = ((words[0]?.[0] || '') + (words[1]?.[0] || '')).toUpperCase() || '·';
  const glyph = item.kind === 'token' ? icon('key', big ? 24 : 17) : item.kind === 'note' ? icon('note', big ? 24 : 17) : esc(initials);
  return `<span class="avatar${big ? ' big' : ''}" style="--av-bg:${bg};--av-ink:${ink}">${glyph}</span>`;
}

function ago(iso) {
  if (!iso) return '';
  const min = Math.max(0, Math.round((Date.now() - new Date(iso).getTime()) / 60000));
  if (min < 1) return t('justNow');
  if (min < 60) return t('minAgo', min);
  if (min < 60 * 24) return t('hAgo', Math.round(min / 60));
  if (min < 60 * 24 * 60) return t('dAgo', Math.round(min / 1440));
  return new Date(iso).toLocaleDateString(LANG === 'pt' ? 'pt-BR' : 'en-GB', { day: '2-digit', month: 'short', year: 'numeric' });
}

function colorize(value) {
  return [...value].map((ch) => (/\d/.test(ch) ? `<span class="d">${ch}</span>` : /[\p{L}]/u.test(ch) ? esc(ch) : `<span class="y">${esc(ch)}</span>`)).join('');
}

const kindOf = (item) => item.kind || 'login';

// Days until a `YYYY-MM-DD` date; negative when past.
function daysLeft(date) {
  const end = new Date(date + 'T23:59:59');
  return isNaN(end) ? null : Math.floor((end - Date.now()) / 86400000);
}

function strength(p) {
  if (!p) return { pct: 0, label: '' };
  let pool = 0;
  if (/[a-z]/.test(p)) pool += 26;
  if (/[A-Z]/.test(p)) pool += 26;
  if (/\d/.test(p)) pool += 10;
  if (/[^A-Za-z0-9]/.test(p)) pool += 30;
  const bits = p.length * Math.log2(pool || 1) * (new Set(p).size < p.length / 2 ? 0.5 : 1);
  if (bits < 60) return { pct: Math.min(40, bits / 1.5), label: t('weak') };
  if (bits < 85) return { pct: 66, label: t('fair') };
  return { pct: 100, label: t('strong') };
}

function toast(text, { seconds = 2.6, action } = {}) {
  const el = document.createElement('div');
  el.className = 'toast';
  el.innerHTML = `<span>${esc(text)}</span>${action ? `<button>${esc(action.label)}</button>` : ''}<i class="bar" style="animation-duration:${seconds}s"></i>`;
  const close = () => el.remove();
  if (action) el.querySelector('button').onclick = () => { action.run(); close(); };
  $toasts.replaceChildren(el);
  setTimeout(close, seconds * 1000);
}

function applyPrefs() {
  setLang(cfg().lang);
  const dark = cfg().theme === 'dark' || (cfg().theme !== 'light' && matchMedia('(prefers-color-scheme: dark)').matches);
  document.documentElement.dataset.theme = dark ? 'dark' : 'light';
}
matchMedia('(prefers-color-scheme: dark)').addEventListener('change', () => S.boot && applyPrefs());

async function savePrefs(patch) {
  Object.assign(cfg(), patch);
  await invoke('set_prefs', { prefs: { lang: cfg().lang, theme: cfg().theme, autolock_minutes: cfg().autolock_minutes, clipboard_seconds: cfg().clipboard_seconds, agent_access: cfg().agent_access, unlock_fx: cfg().unlock_fx || 'full' } });
  applyPrefs();
}

// ---- routing -------------------------------------------------------------

async function start() {
  S.boot = await invoke('boot');
  applyPrefs();
  S.revealed = null;
  closeSheet();
  if (S.boot.stage === 'unlocked') return enterMain();
  if (S.boot.stage === 'locked') return screenLock();
  if (S.boot.stage === 'replaced') return screenReplaced();
  if (S.boot.stage === 'new_device') return screenRecover(true);
  if (S.boot.stage === 'missing') return screenMissing();
  screenWelcome();
}

// While the key is derived the two rings of chain turn, so the wait reads as
// work. When it is done they speed up, the links fly off and the vault shows.
// "silent" keeps the picture and drops the sound; "off", or a system asking
// for less motion, skips both.
let chainSpin = [];
const fxMode = () => (matchMedia('(prefers-reduced-motion: reduce)').matches ? 'off' : cfg().unlock_fx || 'full');

function startChains(gateEl) {
  if (fxMode() === 'off') return;
  if (fxMode() === 'full') FX.prime();
  chainSpin = [...gateEl.querySelectorAll('.crest .ring')].map((ring, i) => ring.animate(
    [{ transform: 'rotate(0deg)' }, { transform: `rotate(${i ? -360 : 360}deg)` }],
    { duration: i ? 4200 : 5600, iterations: Infinity }));
}

function stopChains() {
  chainSpin.forEach((turn) => turn.cancel());
  chainSpin = [];
}

function openingFx(gateEl) {
  if (fxMode() === 'off' || !gateEl.querySelector('.crest')) return Promise.resolve();
  if (fxMode() === 'full') FX.unlock(0.3);
  chainSpin.forEach((turn) => turn.updatePlaybackRate(9));
  gateEl.classList.add('opening');
  return new Promise((done) => setTimeout(() => { chainSpin = []; done(); }, 800));
}

function gate(inner, center = true) {
  $app.innerHTML = `<div class="gate"><div class="gate-card${center ? ' center' : ''}">${inner}</div></div>`;
  $app.querySelector('[autofocus]')?.focus();
}

function screenWelcome() {
  gate(`${MARK(104)}
    <h1 class="wordmark">${APP}</h1>
    <p>${t('tagline')}</p>
    <div class="gate-actions">
      <button class="btn primary big" data-act="goCreate">${t('create')}</button>
      <button class="btn big" data-act="openExisting">${t('openExisting')}</button>
      <button class="btn ghost" data-act="goGithub">${icon('cloud', 16)} ${t('useGithub')}</button>
    </div>`);
}

function githubForm() {
  return `<div class="field"><label for="ghrepo">${t('ghRepo')}</label><input class="input mono" id="ghrepo" placeholder="${t('ghRepoPh')}" spellcheck="false" autocomplete="off"></div>
    <div class="field"><label for="ghtoken">${t('ghToken')}</label><input class="input mono" id="ghtoken" type="password" spellcheck="false" autocomplete="off"><span class="hint">${t('ghTokenHint')}</span></div>
    <div class="error" id="gherr"></div>`;
}

function screenGithub() {
  gate(`${icon('cloud', 30)}
    <h2>${t('ghTitle')}</h2>
    <p>${t('ghBody')}</p>
    ${githubForm()}
    <div class="gate-actions">
      <button class="btn primary big" data-act="githubConnect">${t('ghConnect')}</button>
      <button class="btn ghost" data-act="retry">${t('back')}</button>
    </div>`, false);
  document.getElementById('ghrepo').focus();
}

function syncLabel() {
  const s = S.boot.sync;
  return s.state === 'syncing' ? t('syncing') : s.state === 'error' ? t('syncError') : s.state === 'ok' ? t('syncOk') : t('syncIdle');
}

// The file at the vault's path carries another key than the one this
// computer unlocked there. Neither the passphrase nor the words are asked.
function screenReplaced() {
  gate(`${MARK(56)}
    <h2>${t('replacedTitle')}</h2>
    <p>${t('replacedBody')}</p>
    <div class="path">${esc(S.boot.vault_path)}</div>
    <div class="gate-actions">
      ${S.boot.can_restore ? `<button class="btn primary big" data-act="restoreTrusted">${t('replacedRestore')}</button>` : ''}
      <button class="btn big" data-act="openExisting">${t('openAnother')}</button>
      <button class="btn ghost" data-act="trustHeader">${t('replacedTrust')}</button>
    </div>`);
}

function screenMissing() {
  gate(`${MARK(56)}
    <h2>${t('missingTitle')}</h2>
    <p>${t('missingBody')}</p>
    <div class="path">${esc(S.boot.vault_path)}</div>
    <div class="gate-actions">
      <button class="btn primary big" data-act="retry">${t('retry')}</button>
      <button class="btn big" data-act="openExisting">${t('openAnother')}</button>
      <button class="btn ghost" data-act="goCreate">${t('create')}</button>
    </div>`);
}

function passFields(prefix, label) {
  return `<div class="field"><label for="${prefix}1">${label}</label>
      <div class="input-row"><div class="input-wrap"><input class="input" id="${prefix}1" type="password" autocomplete="off" spellcheck="false" data-in="pass">
      <button class="iconbtn" type="button" data-act="peek" data-for="${prefix}1" tabindex="-1">${icon('eye')}</button></div>
      <button class="btn" type="button" data-act="suggestPass" data-prefix="${prefix}">${icon('refresh', 15)} ${t('suggest')}</button></div>
      <div class="meter"><i id="${prefix}meter"></i></div>
      <div class="meter-row"><span class="hint">${t('passphraseHint')}</span><b id="${prefix}label"></b></div>
    </div>
    <div class="field"><label for="${prefix}2">${t('passphraseAgain')}</label>
      <input class="input" id="${prefix}2" type="password" autocomplete="off" spellcheck="false" data-in="pass">
    </div>`;
}

// Returns the passphrase if both fields agree and it is long enough.
function readPass(prefix, quiet) {
  const a = document.getElementById(prefix + '1').value;
  const b = document.getElementById(prefix + '2').value;
  const s = strength(a);
  const meter = document.getElementById(prefix + 'meter');
  meter.style.width = s.pct + '%';
  meter.style.background = s.pct === 100 ? 'var(--ok)' : 'var(--seal)';
  document.getElementById(prefix + 'label').textContent = s.label;
  const err = a.length < 12 ? t('tooShort') : a !== b ? t('mismatch') : '';
  const box = document.getElementById(prefix + 'err');
  if (box) box.textContent = quiet || !a || (!b && a.length >= 12) ? '' : err;
  return err ? null : a;
}

const C = { path: '', fixed: false };
function screenCreate() {
  gate(`<h2>${t('createTitle')}</h2>
    <div class="field"><span class="label">${t('location')}</span>
      ${C.fixed ? '' : `<button class="btn" data-act="pickNew">${icon('folder', 16)} ${t('chooseLocation')}</button>`}
      <div class="path" id="cpath">${esc(C.path)}</div>
    </div>
    ${passFields('c', t('passphrase'))}
    <div class="error" id="cerr"></div>
    <div class="gate-actions">
      <button class="btn primary big" id="cgo" data-act="create" disabled>${t('createAction')}</button>
      <button class="btn ghost" data-act="retry">${t('back')}</button>
    </div>`, false);
}
function checkCreate() {
  const ok = readPass('c') && C.path;
  document.getElementById('cgo').disabled = !ok;
}

function wordsBox(words) {
  return `<ol class="words" id="kit" data-words="${esc(words)}">${words.split(' ').map((w) => `<li>${esc(w)}</li>`).join('')}</ol>`;
}

function screenRecoveryKit(key) {
  gate(`${icon('key', 30)}
    <h2>${t('recoveryTitle')}</h2>
    <p>${t('recoveryBody')}</p>
    ${wordsBox(key)}
    <button class="btn" data-act="copyKit">${icon('copy', 16)} ${t('copy')}</button>
    <label class="check"><input type="checkbox" id="kept" data-in="kept"> ${t('recoveryKept')}</label>
    <button class="btn primary big" id="kgo" data-act="enter" disabled>${t('continue')}</button>`);
}


async function showApprovals() {
  const $root = document.getElementById('approve-root');
  const list = await invoke('pending_approvals');
  if (!list.length) {
    $root.innerHTML = '';
    return;
  }
  const a = list[0];
  const names = a.names.slice(0, 40).map((n) => `<span>${esc(n)}</span>`).join('') + (a.names.length > 40 ? `<span>+${a.names.length - 40}</span>` : '');
  const button = (decision, label, primary) => `<button class="btn${primary ? ' primary' : ''}" data-act="approve" data-id="${a.id}" data-decision="${decision}">${label}</button>`;
  if (a.kind !== 'run') {
    // The fox command wants to change the vault itself. Asked every time.
    const body = { create: 'changeCreate', replace: 'changeReplace', remove: 'changeRemove', verify: 'verifyBody' }[a.kind];
    const title = a.kind === 'verify' ? t('verifyTitle') : t('changeTitle');
    $root.innerHTML = `<div class="scrim"></div><div class="dialog" role="alertdialog" aria-label="${title}">
      <h3>${icon('terminal', 18)} ${title}</h3>
      <div class="cmd">${esc(a.command)}</div>
      <p>${t(body)}</p>
      <div class="names">${names}</div>
      <div class="dialog-actions">${button('deny', t('approveDeny'))}${button('once', t('changeAllow'), true)}</div>
    </div>`;
    return;
  }
  $root.innerHTML = `<div class="scrim"></div><div class="dialog" role="alertdialog" aria-label="${t('approveTitle')}">
    <h3>${icon('terminal', 18)} ${t('approveTitle')}</h3>
    <div class="cmd">${esc(a.command)}</div>
    <dl class="where"><dt>${t('approveProgram')}</dt><dd>${esc(a.program)}</dd><dt>${t('approveFolder')}</dt><dd>${esc(a.cwd)}</dd></dl>
    <p>${t('approveBody')}</p>
    <div class="names">${names}</div>
    ${a.env?.length ? `<p class="caution">${t('approveEnv')} <span class="mono">${a.env.map(esc).join(', ')}</span></p>` : ''}
    <div class="dialog-actions">${button('deny', t('approveDeny'))}${button('always', t('approveAlways'))}${button('once', t('approveOnce'), true)}</div>
  </div>`;
}

// The vault file is not as its seals say. Nothing is used or changed until
// the person says which differences are theirs.
async function showReview() {
  const $root = document.getElementById('review-root');
  const review = S.boot?.stage === 'unlocked' ? await invoke('pending_review') : null;
  if (!review) {
    S.reviewShown = null;
    $root.innerHTML = '';
    return;
  }
  // Drawn once per list: redrawing would clear the boxes the person ticked.
  const shown = JSON.stringify(review);
  if (S.reviewShown === shown) return;
  S.reviewShown = shown;
  const label = { added: t('reviewAdded'), changed: t('reviewChanged'), removed: t('reviewRemoved') };
  const rows = review.findings.map((f) => `<div class="finding">
      <span class="tag ${f.change}">${label[f.change]}</span>
      <span class="what"><b>${esc(f.title || f.name)}</b>${f.title ? `<code>${esc(f.name)}</code>` : ''}</span>
      ${f.can_undo ? `<label class="undo"><input type="checkbox" data-undo="${esc(f.name)}"> ${t('reviewUndo')}</label>` : ''}
    </div>`).join('');
  $root.innerHTML = `<div class="scrim"></div><div class="dialog" role="alertdialog" aria-label="${t('reviewTitle')}">
    <h3>${icon('shield', 18)} ${t('reviewTitle')}</h3>
    <p>${t('reviewBody')}</p>
    ${review.rollback ? `<div class="banner">${t('reviewRollback')}</div>` : ''}
    ${review.unexplained ? `<div class="banner">${t('reviewUnexplained')}</div>` : ''}
    ${rows ? `<div class="findings">${rows}</div><p>${t('reviewHint')}</p>` : ''}
    <div class="dialog-actions"><button class="btn" data-act="reviewLock">${t('lockNow')}</button><button class="btn primary" data-act="settleReview">${t('reviewConfirm')}</button></div>
  </div>`;
}

function screenLock(message) {
  const file = S.boot.vault_path.split(/[\\/]/).pop();
  gate(`${CREST()}
    <h1 class="wordmark">${APP}</h1>
    <div class="path" title="${esc(S.boot.vault_path)}">${esc(file)}</div>
    ${S.boot.header_changed ? `<div class="banner">${t('headerChanged')}</div>` : ''}
    <form class="gate-actions" data-form="unlock">
      <div class="input-wrap"><input class="input" id="pass" type="password" placeholder="${t('passphrase')}" autocomplete="off" spellcheck="false" autofocus>
      <button class="iconbtn" type="button" data-act="peek" data-for="pass" tabindex="-1">${icon('eye')}</button></div>
      <div class="error" id="lerr">${message || ''}</div>
      <button class="btn primary big" id="ugo">${t('unlock')}</button>
    </form>
    <div class="gate-links">
      <button class="link" data-act="goRecover">${t('useRecovery')}</button>
      <button class="link" data-act="openExisting">${t('openAnother')}</button>
      ${S.boot.synced_elsewhere ? `<button class="link" data-act="useSynced">${t('useSynced')}</button>` : ''}
    </div>`);
}

function screenRecover(newDevice) {
  gate(`<h2>${newDevice ? t('newDeviceTitle') : t('recoverTitle')}</h2>
    ${newDevice ? `<p>${t('newDeviceBody')}</p>` : ''}
    <div class="field"><label for="rkey">${t('recoveryKey')}</label>
      <textarea class="input mono" id="rkey" spellcheck="false" autofocus></textarea></div>
    ${passFields('r', t('newPassphrase'))}
    <div class="error" id="rerr"></div>
    <div class="gate-actions">
      <button class="btn primary big" data-act="recover">${newDevice ? t('newDeviceAction') : t('recoverAction')}</button>
      <button class="btn ghost" data-act="${newDevice ? 'openExisting' : 'retry'}">${newDevice ? t('openAnother') : t('back')}</button>
    </div>`, false);
}

// ---- main ----------------------------------------------------------------

async function enterMain() {
  S.boot.stage = 'unlocked';
  S.lastActive = Date.now();
  $app.innerHTML = `<div class="main" id="main">
    <aside class="rail">
      <div class="brand">${MARK(30)}<span class="wordmark">${APP}</span></div>
      <nav class="groups" id="groups"></nav>
      <div class="rail-foot" id="railfoot"></div>
    </aside>
    <section class="listcol">
      <div class="listhead">
        <div class="searchbox">${icon('search', 16)}<input class="input" id="q" placeholder="${t('search')}" spellcheck="false" data-in="query" value="${esc(S.query)}"></div>
        <button class="btn primary" data-act="new" title="Ctrl+N">${icon('plus', 16)} ${t('new')}</button>
      </div>
      <div class="listmeta" id="listmeta"></div>
      <div class="list" id="list"></div>
    </section>
    <section class="detail" id="detail"></section>
  </div>`;
  await refresh();
  checkAsk();
  if (S.boot.first_seal) {
    S.boot.first_seal = false;
    toast(t('firstSeal'), { seconds: 12 });
  }
}

async function refresh() {
  try {
    S.items = await invoke('list');
    S.folders = await invoke('list_folders');
  } catch (e) {
    return start();
  }
  if (S.pendingDelete) S.items = S.items.filter((i) => i.name !== S.pendingDelete.name);
  if (S.selected && !S.items.some((i) => i.name === S.selected)) S.selected = null;
  // The file may have changed outside the window: read the open note again.
  S.noteStale = true;
  renderRail();
  renderList();
  renderDetail();
  showReview();
}

function groupsOf() {
  const map = new Map();
  for (const f of S.folders) map.set(f, 0);
  for (const i of S.items) map.set(i.group, (map.get(i.group) || 0) + 1);
  return [...map.entries()].sort(([a], [b]) => (a === '') - (b === '') || a.localeCompare(b));
}

const vaultLabel = (name) => name || t('mainVault');

function renderVaultSwitch(menu) {
  const $v = document.getElementById('vaultswitch');
  if (!$v) return;
  let html = `<button class="vaultbtn" data-act="vaultMenu" title="${t('vaults')}">${icon('shield', 16)}<span class="name">${esc(vaultLabel(S.boot.vault_name))}</span><span class="chev">${icon('chevron', 15)}</span></button>`;
  if (menu) {
    html += `<div class="vaultmenu" id="vaultmenu">${menu.map((v) => `<button class="nav" data-act="switchVault" data-file="${esc(v.file)}" aria-current="${v.current}"><span class="name">${esc(vaultLabel(v.name))}</span>${v.current ? `<span class="check">${icon('check', 14)}</span>` : ''}<span class="count">${v.items}</span></button>`).join('')}
      <form class="newrow" data-form="newVault"><input class="input" id="newvaultname" placeholder="${t('vaultName')}" spellcheck="false" autocomplete="off"><button class="btn primary">${t('createShort')}</button></form></div>`;
  }
  $v.innerHTML = html;
}

async function openVault(boot) {
  S.boot = { ...boot, sync: S.boot.sync };
  Object.assign(S, { selected: null, revealed: null, group: '*', kind: '*', query: '', viewing: false });
  document.getElementById('q').value = '';
  await refresh();
}

function renderRail() {
  renderVaultSwitch(null);
  const nav = (id, label, count, glyph) => `<button class="nav" data-act="group" data-group="${esc(id)}" aria-current="${S.group === id}" title="${esc(label)}">${glyph}<span class="name">${esc(label)}</span><span class="count">${count}</span></button>`;
  let html = nav('*', t('all'), S.items.length, icon('layers', 17));
  const groups = groupsOf();
  html += `<div class="rail-label">${t('folders')}</div>`;
  for (const [g, n] of groups) {
    if (g === '' && groups.length === 1) continue; // nothing is in a folder yet
    html += nav(g, g || t('noGroup'), n, g ? icon('folder', 17) : `<i class="dot" style="background:var(--line-2)"></i>`);
  }
  html += S.addingFolder
    ? `<form class="folderform" data-form="newFolder"><input class="input" id="foldername" placeholder="${t('folderName')}" spellcheck="false" autocomplete="off"></form>`
    : `<button class="nav add" data-act="newFolder" title="${t('newFolder')}">${icon('plus', 17)}<span class="name">${t('newFolder')}</span></button>`;
  document.getElementById('groups').innerHTML = html;
  const on = cfg().agent_access;
  document.getElementById('railfoot').innerHTML = `
    <div class="agent" title="${esc(t('agentHint'))}">
      <div class="txt"><b>${t('agent')}</b><span class="${on ? 'on' : ''}">${on ? t('agentOn') : t('agentOff')}</span></div>
      <button class="switch" role="switch" aria-checked="${on}" aria-label="${t('agent')}" data-act="toggleAgent"></button>
    </div>
    ${S.boot.synced_elsewhere ? `<button class="nav" data-act="useSynced" title="${esc(S.boot.sync.repo)}">${icon('cloud', 17)}<span class="name">${t('useSynced')}</span></button>` : S.boot.sync.enabled ? `<button class="nav ${S.boot.sync.state === 'error' ? 'bad' : ''}" data-act="syncNow" title="${esc(S.boot.sync.error || S.boot.sync.repo)}">${icon('cloud', 17)}<span class="name">${syncLabel()}</span></button>` : ''}
    <button class="nav" data-act="activity" title="${t('activity')}">${icon('activity', 17)}<span class="name">${t('activity')}</span></button>
    <button class="nav" data-act="settings" title="${t('settings')}">${icon('settings', 17)}<span class="name">${t('settings')}</span></button>
    <button class="nav" data-act="lock" title="${t('lockNow')} (Ctrl+L)">${icon('lock', 17)}<span class="name">${t('lockNow')}</span></button>`;
}

function visibleItems() {
  const q = fold(S.query.trim());
  return S.items
    .filter((i) => (S.group === '*' || i.group === S.group) && (S.kind === '*' || (S.kind === 'bad' ? checkState(i) === 'bad' : S.kind === 'unchecked' ? isLogin(i) && !i.checked : S.kind === 'twins' ? twinsOf(i).length > 0 : kindOf(i) === S.kind)) && (!q || fold([i.title, i.name, i.user, i.url, i.group].join(' ')).includes(q)))
    .sort((a, b) => (S.group === '*' && !q ? (a.group === '') - (b.group === '') || a.group.localeCompare(b.group) : 0) || (a.title || a.name).localeCompare(b.title || b.name));
}

// The type filter sits with the list and starts on "all".
const isLogin = (i) => kindOf(i) === 'login' && i.sealed;
const checkState = (i) => (i.checked || '').split(' ')[0];

// Two logins for the same site and username: one of them is probably stale.
// The passwords are not compared; the window does not have them.
const siteOf = (url) => (url || '').trim().toLowerCase().replace(/^[a-z]+:\/\//, '').split(/[/?#]/)[0].split('@').pop().replace(/^www\./, '');
let twinCache = { items: null, map: null };
function twinsOf(i) {
  if (twinCache.items !== S.items) {
    const map = new Map();
    for (const item of S.items) {
      const site = isLogin(item) ? siteOf(item.url) : '';
      if (!site) continue;
      const place = `${site}|${(item.user || '').trim().toLowerCase()}`;
      map.set(place, [...(map.get(place) || []), item]);
    }
    twinCache = { items: S.items, map };
  }
  const site = isLogin(i) ? siteOf(i.url) : '';
  if (!site) return [];
  return (twinCache.map.get(`${site}|${(i.user || '').trim().toLowerCase()}`) || []).filter((other) => other.name !== i.name);
}
function twinBlock(i) {
  const twins = twinsOf(i);
  if (!twins.length) return '';
  return `<div class="checkrow twin"><span class="state">${icon('copy', 15)} ${t('twinNote', twins.length)}</span>
    <span class="acts">${twins.slice(0, 4).map((o) => `<button class="btn" data-act="select" data-name="${o.name}">${esc(o.title || o.name)}</button>`).join('')}</span></div>`;
}

// Whether the login was tried on its site, and the ways to find out.
function checkBlock(i) {
  if (!isLogin(i)) return '';
  if (S.checking === i.name) {
    const site = i.url.replace(/^[a-z]+:\/\//i, '').split(/[/?#]/)[0];
    return `<div class="checkrow ask"><span class="state">${esc(t('checkAsk', site))}</span>
      <span class="acts"><button class="btn" data-act="checkCancel">${t('cancel')}</button><button class="btn primary" data-act="checkGo">${t('checkGo')}</button></span></div>`;
  }
  const [state, when] = (i.checked || '').split(' ');
  const label = { ok: 'checkOk', '2fa': 'check2fa', bad: 'checkBad' }[state];
  const status = `<span class="state">${icon(state === 'bad' ? 'x' : state ? 'check' : 'help', 15)} ${label ? esc(t(label, ago(when))) : t('checkNever')}</span>`;
  // One thing to do at a time: the test, or, for a site that cannot be tested here, one question.
  if (S.manual === i.name || !i.url) {
    return `<div class="checkrow ${state || 'never'}">${status}
      <span class="acts"><span class="q">${t('checkManualAsk')}</span><button class="btn" data-act="markChecked" data-result="ok">${t('yes')}</button><button class="btn" data-act="markChecked" data-result="bad">${t('no')}</button></span></div>`;
  }
  return `<div class="checkrow ${state || 'never'}">${status}
    <span class="acts"><button class="btn" data-act="checkAsk">${t('checkTest')}</button></span></div>`;
}

function kindFilter() {
  const present = ['login', 'token', 'note'].filter((k) => S.items.some((i) => kindOf(i) === k));
  const logins = S.items.some(isLogin);
  if (logins) {
    const has = { bad: (i) => checkState(i) === 'bad', unchecked: (i) => isLogin(i) && !i.checked, twins: (i) => twinsOf(i).length > 0 };
    const extra = [['unchecked', t('filterUnchecked')], ['bad', t('filterBad')], ['twins', t('filterTwins')]].filter(([k]) => S.kind === k || S.items.some(has[k]));
    const options = [...(present.length > 1 ? present.map((k) => [k, t('kindsPlural')[k]]) : []), ...extra];
    if (!options.length) return '';
    return `<select class="input kindsel" data-in="kindfilter" aria-label="${t('kind')}"><option value="*">${t('allKinds')}</option>${options.map(([k, label]) => `<option value="${k}" ${S.kind === k ? 'selected' : ''}>${label}</option>`).join('')}</select>`;
  }
  if (present.length < 2 && S.kind === '*') return '';
  return `<select class="input kindsel" data-in="kindfilter" aria-label="${t('kind')}"><option value="*">${t('allKinds')}</option>${present.map((k) => `<option value="${k}" ${S.kind === k ? 'selected' : ''}>${t('kindsPlural')[k]}</option>`).join('')}</select>`;
}

function renderList() {
  const items = visibleItems();
  const $list = document.getElementById('list');
  const inFolder = S.group !== '*' && S.group !== '';
  document.getElementById('listmeta').innerHTML = S.renamingFolder && inFolder
    ? `<form data-form="renameFolder"><input class="input" id="folderrename" value="${esc(S.group)}" spellcheck="false" autocomplete="off"><button class="btn primary" style="height:30px">${t('save')}</button></form>`
    : `<span class="grow">${S.items.length || inFolder ? t('entries', items.length) : ''}</span>${kindFilter()}${inFolder ? `<button class="iconbtn" data-act="renameFolder" title="${t('rename')}" aria-label="${t('rename')}">${icon('edit', 15)}</button><button class="iconbtn" data-act="deleteFolder" title="${t('deleteFolder')}" aria-label="${t('deleteFolder')}">${icon('trash', 15)}</button>` : ''}`;
  if (inFolder && !items.length && !S.query.trim()) {
    $list.innerHTML = `<div class="empty"><div class="in"><span class="glyph">${icon('folder', 24)}</span><b>${esc(S.group)}</b><button class="btn primary" data-act="new">${icon('plus', 16)} ${t('newEntry')}</button></div></div>`;
    return;
  }
  if (!S.items.length) {
    $list.innerHTML = `<div class="empty"><div class="in"><span class="glyph">${icon('shield', 26)}</span><b>${t('emptyVault')}</b><span>${t('emptyVaultBody')}</span><button class="btn primary" data-act="new">${icon('plus', 16)} ${t('newEntry')}</button></div></div>`;
    return;
  }
  if (!items.length) {
    $list.innerHTML = `<div class="empty"><div class="in"><span class="glyph">${icon('search', 24)}</span><b>${t('noResults')}</b></div></div>`;
    return;
  }
  const headers = S.group === '*' && !S.query.trim();
  let html = '', last = null;
  for (const i of items) {
    if (headers && i.group !== last) {
      html += `<div class="grouphead">${esc(i.group || t('noGroup'))}</div>`;
      last = i.group;
    }
    html += `<button class="row" data-act="select" data-name="${i.name}" aria-selected="${S.selected === i.name}">
      ${avatar(i)}<span class="txt"><div class="t">${checkState(i) === 'bad' ? `<i class="baddot" title="${t('checkBadShort')}"></i>` : ''}${esc(i.title || i.name)}</div><div class="s">${esc(kindOf(i) === 'note' ? t('kinds').note : i.user || i.name)}</div></span>
    </button>`;
  }
  $list.innerHTML = html;
}

function field(label, valueHtml, actions, cls = '') {
  return `<div class="frow"><div class="txt"><div class="label">${label}</div><div class="v ${cls}">${valueHtml}</div></div><div class="acts">${actions}</div></div>`;
}
const act = (name, ico, label, extra = '') => `<button class="iconbtn" data-act="${name}" ${extra} title="${label}" aria-label="${label}">${icon(ico)}</button>`;

function renderDetail() {
  const $d = document.getElementById('detail');
  document.getElementById('main').classList.toggle('viewing', S.viewing && !!S.selected);
  const i = S.items.find((x) => x.name === S.selected);
  if (!i) {
    $d.innerHTML = S.items.length ? `<div class="empty"><div class="in"><span class="glyph">${MARK(30)}</span><span>${t('pickOne')}</span></div></div>` : '';
    return;
  }
  const shown = S.revealed?.name === i.name ? S.revealed.value : null;
  let rows = '';
  if (i.user) rows += field(t('username'), esc(i.user), act('copy', 'copy', t('copy'), 'data-field="user"'));
  const kind = kindOf(i);
  const vlabel = kind === 'token' ? t('tokenLabel') : kind === 'note' ? t('noteText') : t('password');
  if (kind === 'note' && i.sealed) rows += field(vlabel, shown === null ? '••••••••••••••••' : esc(shown), act('reveal', shown === null ? 'eye' : 'eyeOff', shown === null ? t('show') : t('hide')) + act('copy', 'copy', t('copy'), 'data-field="value"'), shown === null ? 'dots' : 'note');
  else rows += i.sealed
    ? field(vlabel, shown === null ? '••••••••••••••••' : colorize(shown), act('reveal', shown === null ? 'eye' : 'eyeOff', shown === null ? t('show') : t('hide')) + act('copy', 'copy', t('copy'), 'data-field="value"'), shown === null ? 'dots' : 'mono')
    : field(t('value'), shown === null ? '' : esc(shown), act('copy', 'copy', t('copy'), 'data-field="value"'), 'mono');
  if (i.expires) {
    const left = daysLeft(i.expires);
    const when = new Date(i.expires + 'T12:00:00').toLocaleDateString(LANG === 'pt' ? 'pt-BR' : 'en-GB', { day: '2-digit', month: 'short', year: 'numeric' });
    rows += field(t('expires'), `${esc(when)}${left !== null && left < 30 ? ` <span class="chip warn">${left < 0 ? t('expired') : t('expiresIn', left)}</span>` : ''}`, '');
  }
  if (i.url) rows += field(t('website'), esc(i.url.replace(/^https?:\/\//, '')), act('openUrl', 'external', t('open')) + act('copy', 'copy', t('copy'), 'data-field="url"'));
  rows += field(t('scriptName'), esc(i.name), act('copy', 'copy', t('copy'), 'data-field="name"'), 'mono');
  const noteText = S.note?.name === i.name ? S.note.text : i.note;
  if (noteText && kind !== 'note') rows += field(t('note'), esc(noteText), '', 'note');

  $d.innerHTML = `<div class="detail-in">
    <div class="dhead">
      <button class="iconbtn backbtn" data-act="backToList" aria-label="${t('back')}">${icon('back')}</button>
      ${avatar(i, true)}
      <div><h2 class="${(i.title || i.name).length > 26 ? 'long' : ''}">${esc(i.title || i.name)}</h2>
        <div class="sub">${kind !== 'login' ? `<span class="chip">${t('kinds')[kind]}</span>` : ''}${i.group ? `<span class="chip">${esc(i.group)}</span>` : ''}<span class="chip ${i.sealed ? 'sealed' : ''}">${i.sealed ? icon('lock', 11) : ''}${i.sealed ? t('sealed') : t('plain')}</span></div></div>
      <div class="dactions">
        <button class="btn" data-act="edit">${icon('edit', 15)} ${t('edit')}</button>
        <button class="iconbtn" data-act="remove" title="${t('remove')}" aria-label="${t('remove')}">${icon('trash')}</button>
      </div>
    </div>
    <div class="card">${rows}</div>
    ${checkBlock(i)}
    ${twinBlock(i)}
    <div class="dfoot">${i.updated ? `${t('updated')} ${ago(i.updated)}` : ''}</div>
  </div>`;
  if (!i.sealed && shown === null) reveal(i.name);
  // The note is sealed with the value: fetch it once for the open entry.
  if (S.note?.name !== i.name || S.noteStale) {
    if (S.note?.name !== i.name) S.note = { name: i.name, text: i.note || '' };
    S.noteStale = false;
    invoke('note_of', { name: i.name }).then((text) => {
      if (S.note?.name === i.name && text !== S.note.text) {
        S.note.text = text;
        if (S.selected === i.name) renderDetail();
      }
    }).catch(() => {});
  }
}

let hideTimer;
async function reveal(name) {
  const value = await invoke('reveal', { name });
  S.revealed = { name, value };
  clearTimeout(hideTimer);
  const item = S.items.find((x) => x.name === name);
  if (item?.sealed) hideTimer = setTimeout(() => { S.revealed = null; if (S.boot.stage === 'unlocked') renderDetail(); }, 30000);
  if (S.selected === name) renderDetail();
}

function select(name, viewing = true) {
  if (S.selected !== name) S.revealed = null;
  S.selected = name;
  S.viewing = viewing;
  renderList();
  renderDetail();
}

async function doLock() {
  await flushDelete();
  await invoke('lock_vault');
  S.revealed = null;
  S.note = null;
  S.selected = null;
  S.query = '';
  start();
}

async function flushDelete() {
  const p = S.pendingDelete;
  if (!p) return;
  clearTimeout(p.timer);
  S.pendingDelete = null;
  await invoke('delete_item', { name: p.name });
}

// ---- sheets --------------------------------------------------------------

function openSheet(kind, title, body, foot = '') {
  S.sheet = kind;
  $sheet.innerHTML = `<div class="scrim" data-act="closeSheet"></div>
    <aside class="sheet" role="dialog" aria-label="${esc(title)}">
      <div class="sheet-head"><h3>${esc(title)}</h3><button class="iconbtn" data-act="closeSheet" aria-label="${t('cancel')}">${icon('x')}</button></div>
      <div class="sheet-body">${body}</div>
      ${foot ? `<div class="sheet-foot">${foot}</div>` : ''}
    </aside>`;
  $sheet.querySelector('[autofocus]')?.focus();
}
function closeSheet() {
  // An export left unanswered does not stay in memory.
  if (S.sheet === 'import' && I.plan) { I.plan = null; invoke('import_cancel'); }
  S.sheet = null;
  $sheet.innerHTML = '';
}

// ---- importing passwords from another app ---------------------------------
// The window knows titles, usernames, sites, dates and lengths. The passwords
// stay in the app's memory until the person decides.
const I = { plan: null, picks: [] };
const NEEDS_CHOICE = -2, LEFT_OUT = -1;

function openImport(plan) {
  I.plan = plan;
  I.picks = plan.groups.map((g) => (g.exists ? LEFT_OUT : g.decided ? 0 : NEEDS_CHOICE));
  I.keep = plan.keep_file;
  renderImport();
}

function renderImport() {
  const p = I.plan;
  const count = (test) => I.picks.filter(test).length;
  const entering = count((x) => x >= 0), choosing = count((x) => x === NEEDS_CHOICE);
  const existing = p.groups.filter((g) => g.exists).length;
  const repeats = p.groups.reduce((sum, g) => sum + g.repeats, 0);
  const facts = [
    existing ? t('importExisting', existing) : '',
    repeats ? t('importRepeats', repeats) : '',
    p.no_password ? t('importNoPassword', p.no_password) : '',
    p.other_kinds ? t('importOtherKinds', p.other_kinds) : '',
  ].filter(Boolean);
  const option = (c, n, g) => `<option value="${n}">${c.date || t('importNoDate')} · ${t('importChars', c.length)}${n === 0 && g.decided ? ` · ${t('importNewest')}` : ''}</option>`;
  const rows = p.groups.map((g, i) => {
    const pick = I.picks[i];
    const where = [g.user, g.host].filter(Boolean).map(esc).join(' · ');
    const choice = g.exists
      ? `<span class="chip">${t('importInVault')}</span>`
      : g.candidates.length > 1
        ? `<select class="input slim${pick === NEEDS_CHOICE ? ' ask' : ''}" data-in="importChoice" data-i="${i}" aria-label="${t('importWhich')}">
            ${g.decided ? '' : `<option value="${NEEDS_CHOICE}">${t('importWhich', g.candidates.length)}</option>`}
            ${g.candidates.map((c, n) => option(c, n, g)).join('')}</select>`
        : '';
    return `<div class="imp${pick === LEFT_OUT ? ' out' : ''}" data-i="${i}">
      <input type="checkbox" data-in="importTick" data-i="${i}" ${pick !== LEFT_OUT ? 'checked' : ''} ${g.exists ? 'disabled' : ''} aria-label="${esc(g.title)}">
      <div class="txt"><div class="t">${esc(g.title)}</div><div class="s">${where}</div></div>${choice}</div>`;
  }).join('');
  const body = `<div class="hint">${esc(p.has_file ? t('importFrom', p.file, t('importFormats')[p.format]) : `${p.file}.`)}${p.by_command ? ` ${t('importByCommand')}` : ''}</div>
    ${facts.length ? `<div class="hint">${facts.join(' ')}</div>` : ''}
    <div class="implist">${rows}</div>
    ${p.has_file ? `<label class="check"><input type="checkbox" data-in="importKeep" ${I.keep ? '' : 'checked'}> ${t('importDelete')}</label>` : ''}
    <div class="error" id="imperr">${choosing ? t('importChoose', choosing) : ''}</div>`;
  const scroll = $sheet.querySelector('.sheet-body')?.scrollTop || 0;
  openSheet('import', t('importTitle'), body, `<button class="btn" data-act="closeSheet">${t('cancel')}</button><button class="btn primary" data-act="importApply" ${entering && !choosing ? '' : 'disabled'}>${t('importGo', entering)}</button>`);
  for (const sel of $sheet.querySelectorAll('select[data-in=importChoice]')) sel.value = String(I.picks[sel.dataset.i] >= 0 ? I.picks[sel.dataset.i] : I.plan.groups[sel.dataset.i].decided ? 0 : NEEDS_CHOICE);
  $sheet.querySelector('.sheet-body').scrollTop = scroll;
}

// The `fox` command brought an export, or took one back.
async function checkImport() {
  if (S.boot?.stage !== 'unlocked') return;
  const plan = await invoke('import_pending');
  if (plan) openImport(plan);
  else if (S.sheet === 'import') { I.plan = null; closeSheet(); }
}

async function showImportUndo() {
  const zone = document.getElementById('importundo');
  if (!zone) return;
  const n = await invoke('import_undoable');
  zone.innerHTML = n ? `<button class="btn" data-act="importUndo">${t('importUndo', n)}</button>` : '';
}

const E = {};
function openEditor(item, ask) {
  Object.assign(E, { original: item?.name ?? null, nameTouched: !!item || !!ask?.name, recipe: { length: 24, digits: true, symbols: true }, gen: false, secret: item ? item.sealed : true, kind: item ? kindOf(item) : S.kind !== '*' ? S.kind : 'login' });
  const glyphs = { login: 'user', token: 'key', note: 'note' };
  const v = item || { expires: '', name: ask?.name || '', title: ask?.title || '', group: ask?.group || (S.group !== '*' ? S.group : ''), user: ask?.user || '', url: ask?.url || '', note: '' };
  const groups = groupsOf().map(([g]) => g).filter(Boolean);
  openSheet('editor', item ? t('editEntry') : t('newEntry'), `
    ${ask ? `<div class="banner">${icon('terminal', 15)} ${esc(t('askBanner', ask.name))}</div>` : ''}
    <div class="seg wide" id="ekind">${['login', 'token', 'note'].map((k) => `<button type="button" data-act="setKind" data-kind="${k}" aria-pressed="${E.kind === k}">${icon(glyphs[k], 15)} ${t('kinds')[k]}</button>`).join('')}</div>
    <div class="field"><label for="etitle">${t('title')}</label><input class="input" id="etitle" data-in="etitle" value="${esc(v.title)}" spellcheck="false" ${ask ? '' : 'autofocus'}></div>
    <div class="two">
      <div class="field no-note no-token"><label for="euser">${t('username')}</label><input class="input" id="euser" value="${esc(v.user)}" spellcheck="false" autocomplete="off"></div>
      <div class="field"><label for="egroup">${t('group')}</label><select class="input full" id="egroup"><option value="">${t('noGroup')}</option>${[...new Set([...groups, v.group].filter(Boolean))].map((g) => `<option value="${esc(g)}" ${g === v.group ? 'selected' : ''}>${esc(g)}</option>`).join('')}</select></div>
    </div>
    <div class="field only-note"><label for="etext">${t('noteText')}</label><textarea class="input tall" id="etext" spellcheck="false" placeholder="${item ? t('keepValue') : ''}"></textarea><span class="hint">${t('noteTextHint')}</span></div>
    <div class="field no-note"><label for="evalue" id="evlabel"></label>
      <div class="input-row">
        <div class="input-wrap"><input class="input mono" id="evalue" type="password" autocomplete="off" spellcheck="false" placeholder="${item ? t('keepValue') : ''}" ${ask ? 'autofocus' : ''}>
          <button class="iconbtn" type="button" data-act="peek" data-for="evalue" tabindex="-1">${icon('eye')}</button></div>
        <button class="btn" type="button" data-act="gen">${icon('refresh', 15)} ${t('generate')}</button>
      </div>
      <div class="genbox" id="genbox" hidden>
        <div class="genrow"><span>${t('length')}</span><input type="range" min="12" max="64" value="24" id="glen" data-in="gen"><output id="glenout">24</output></div>
        <div class="genrow"><span style="flex:1">${t('symbols')}</span><button class="switch" role="switch" aria-checked="true" id="gsym" data-act="genSymbols" type="button"></button></div>
      </div>
    </div>
    <div class="field only-token"><label for="eexpires">${t('expires')}</label><input class="input" id="eexpires" type="date" value="${esc(v.expires || '')}"></div>
    <div class="field no-note"><label for="eurl">${t('website')}</label><input class="input" id="eurl" value="${esc(v.url)}" placeholder="https://" spellcheck="false"></div>
    <div class="field no-note"><label for="enote">${t('note')}</label><textarea class="input" id="enote" data-in="enote" spellcheck="false">${esc(v.note)}</textarea></div>
    <div class="field"><label for="ename">${t('scriptName')}</label><input class="input mono" id="ename" data-in="ename" value="${esc(v.name)}" spellcheck="false" autocomplete="off"><span class="hint">${t('nameHint')}</span></div>
    <div class="error" id="eerr"></div>`,
    `<button class="btn" data-act="closeSheet">${t('cancel')}</button><button class="btn primary" data-act="saveItem">${t('save')}</button>`);
  applyKind();
  // The entry's note is sealed: bring it into the form before it can be saved.
  E.noteTouched = false;
  E.notePromise = item
    ? invoke('note_of', { name: item.name }).then((text) => {
        const box = document.getElementById('enote');
        if (box && E.original === item.name && !E.noteTouched) box.value = text;
      }).catch(() => {})
    : null;
  // A note is edited, not retyped: bring its text into the form.
  E.loadedText = null;
  if (item && item.sealed && kindOf(item) === 'note') {
    const name = item.name;
    invoke('reveal', { name }).then((text) => {
      const box = document.getElementById('etext');
      if (box && E.original === name) {
        box.value = text;
        box.placeholder = '';
        E.loadedText = text;
      }
    });
  }
}

function applyKind() {
  $sheet.querySelector('.sheet-body').dataset.kind = E.kind;
  for (const b of document.querySelectorAll('#ekind button')) b.setAttribute('aria-pressed', b.dataset.kind === E.kind);
  document.getElementById('evlabel').textContent = !E.secret ? t('value') : E.kind === 'token' ? t('tokenLabel') : t('password');
}

async function regenerate() {
  const input = document.getElementById('evalue');
  input.value = await invoke('generate', { recipe: E.recipe });
  input.type = 'text';
}

async function saveItem() {
  if (E.notePromise) await E.notePromise;
  const val = (id) => document.getElementById(id).value;
  const err = (m) => { document.getElementById('eerr').textContent = m; };
  const title = val('etitle').trim();
  const name = val('ename').trim();
  const note = E.kind === 'note';
  const value = note ? val('etext') : val('evalue');
  if (!title) return err(t('titleRequired'));
  if (!/^[A-Z_][A-Z0-9_]*$/.test(name)) return err(t('invalidName'));
  if (value === '' && !E.original) return err(t('valueRequired'));
  const form = { original: E.original, name, title, group: val('egroup'), user: note || E.kind === 'token' ? '' : val('euser'), url: note ? '' : val('eurl'), note: note ? '' : val('enote'), kind: E.kind, expires: E.kind === 'token' ? val('eexpires') : '', value: (value === '' && E.original) || (note && value === E.loadedText) ? null : value, secret: note ? true : E.secret };
  try {
    await invoke('save_item', { form });
  } catch (e) {
    return err(e === 'duplicate' ? t('duplicate') : e === 'invalid_name' ? t('invalidName') : e === 'changed_outside' ? t('changedOutside') : String(e));
  }
  closeSheet();
  S.revealed = null;
  S.note = null;
  S.selected = name;
  S.viewing = true;
  await refresh();
  toast(t('saved'));
}

async function openActivity() {
  const list = await invoke('activity');
  const body = list.length
    ? list.map((a) => {
        const done = { create: 'actCreated', replace: 'actReplaced', remove: 'actRemoved' }[a.kind];
        const what = a.kind === 'ask' ? t('asked') : !a.allowed ? t('refused') : done ? t(done) : t('used', a.names.length);
        return `<div class="act ${a.allowed ? '' : 'no'}"><span class="glyph">${icon(a.kind === 'ask' ? 'edit' : a.allowed ? 'terminal' : 'x', 16)}</span><div class="txt">
          <div class="cmd">${esc(a.command || a.names[0] || '')}</div><div class="meta">${what} · ${ago(a.time)}</div>
          ${a.command && a.names.length ? `<div class="names">${a.names.map((n) => `<span>${esc(n)}</span>`).join('')}</div>` : ''}</div></div>`;
      }).join('')
    : `<div class="empty"><div class="in"><span class="glyph">${icon('terminal', 24)}</span><b>${t('noActivity')}</b><span>${t('noActivityBody')}</span></div></div>`;
  openSheet('activity', t('activity'), `<div>${body}</div>`);
}

function openSettings(extra = '') {
  const seg = (key, options) => `<div class="seg">${options.map(([v, l]) => `<button data-act="pref" data-key="${key}" data-value="${v}" aria-pressed="${String(cfg()[key]) === String(v)}">${l}</button>`).join('')}</div>`;
  const sel = (key, options) => `<select class="input" data-in="pref" data-key="${key}">${options.map(([v, l]) => `<option value="${v}" ${(cfg()[key] ?? 'full') === v ? 'selected' : ''}>${l}</option>`).join('')}</select>`;
  openSheet('settings', t('settings'), `
    <div class="setrow"><span>${t('language')}</span>${seg('lang', [['pt', 'Português'], ['en', 'English']])}</div>
    <div class="setrow"><span>${t('theme')}</span>${seg('theme', [['system', t('themeSystem')], ['light', t('themeLight')], ['dark', t('themeDark')]])}</div>
    <div class="setrow"><span>${t('autolock')}</span>${sel('autolock_minutes', [[1, t('minutes', 1)], [5, t('minutes', 5)], [15, t('minutes', 15)], [60, t('minutes', 60)], [0, t('never')]])}</div>
    <div class="setrow"><span>${t('unlockFx')}</span>${sel('unlock_fx', [['full', t('fxFull')], ['silent', t('fxSilent')], ['off', t('fxOff')]])}</div>
    <div class="setrow"><span>${t('clipboard')}</span>${sel('clipboard_seconds', [[15, t('seconds', 15)], [30, t('seconds', 30)], [90, t('seconds', 90)], [0, t('never')]])}</div>
    <div class="toggle-row"><div class="txt"><b>${t('agent')}</b><span class="hint">${t('agentHint')}</span></div><button class="switch" role="switch" aria-checked="${cfg().agent_access}" data-act="toggleAgent"></button></div>
    ${cfg().agent_allowed?.length ? `<div class="setrow"><span class="hint">${t('allowedCount', cfg().agent_allowed.length)}</span><button class="btn" data-act="forgetAllowed">${t('forget')}</button></div>` : ''}
    <div class="section-title">${t('vaultFile')}</div>
    <div class="path">${esc(S.boot.vault_path)}</div>
    <div class="input-row"><button class="btn" data-act="openExisting">${t('openAnother')}</button></div>
    <div class="section-title">${t('importTitle')}</div>
    <div class="hint">${t('importBody')}</div>
    <div class="input-row"><button class="btn" data-act="importPick">${icon('download', 15)} ${t('importPick')}</button><button class="btn" data-act="importOnePassword">${t('importOp')}</button><span id="importundo"></span></div>
    <div class="error" id="imppickerr"></div>
    <div class="section-title">${t('ghTitle')}</div>
    ${S.boot.sync.enabled
      ? `<div class="setrow"><span class="mono">${esc(S.boot.sync.repo)}</span><span class="hint">${syncLabel()}</span></div>
         ${S.boot.sync.error ? `<div class="error">${esc(S.boot.sync.error)}</div>` : ''}
         <div class="input-row"><button class="btn" data-act="syncNow">${icon('refresh', 15)} ${t('syncNow')}</button></div>`
      : `<div class="hint">${t('ghBody')}</div>${githubForm()}<div class="input-row"><button class="btn primary" data-act="githubConnect">${t('ghConnect')}</button></div>`}
    <div class="section-title">${t('passphrase')}</div>
    <div id="passzone" style="display:grid;gap:12px">${extra || `<div class="input-row"><button class="btn" data-act="showChangePass">${t('changePassphrase')}</button><button class="btn" data-act="showRecoveryAsk">${t('showRecovery')}</button></div>`}</div>
    <div class="section-title">${APP} ${esc(S.boot.version)}</div>
    <div class="hint">${t('about')}</div>`);
}

// ---- actions -------------------------------------------------------------

const ACT = {
  goCreate: () => { C.path = ''; C.fixed = false; screenCreate(); },
  goGithub: () => screenGithub(),
  async githubConnect(el) {
    const err = document.getElementById('gherr');
    err.textContent = '';
    el.disabled = true;
    try {
      const r = await invoke('github_connect', { repo: document.getElementById('ghrepo').value, token: document.getElementById('ghtoken').value });
      if (r.outcome === 'empty') {
        C.path = r.path;
        C.fixed = true;
        return screenCreate();
      }
      await start();
      if (r.outcome === 'moved') toast(t('ghMoved'), { seconds: 4 });
    } catch (e) {
      err.textContent = t('ghErr')[e] || String(e);
      el.disabled = false;
    }
  },
  async syncNow() {
    await invoke('sync_now');
  },
  retry: () => start(),
  goRecover: () => screenRecover(),
  enter: () => enterMain(),
  async pickNew() {
    const path = await invoke('pick_new_vault');
    if (path) { C.path = path; document.getElementById('cpath').textContent = path; checkCreate(); }
  },
  async openExisting() {
    const path = await invoke('pick_existing_vault');
    if (!path) return;
    try {
      await flushDelete();
      await invoke('open_vault', { path });
      S.selected = null;
      start();
    } catch (e) { toast(String(e), { seconds: 5 }); }
  },
  async create(el) {
    const pass = readPass('c');
    if (!pass || !C.path) return;
    el.disabled = true;
    try {
      const key = await invoke('create_vault', { path: C.path, passphrase: pass, lang: LANG });
      S.boot = await invoke('boot');
      screenRecoveryKit(key);
    } catch (e) {
      document.getElementById('cerr').textContent = e === 'exists' ? t('fileExists') : String(e);
      el.disabled = false;
    }
  },
  async copyKit(el) {
    await invoke('copy_text', { text: document.getElementById('kit').dataset.words, secret: true });
    toast(t('copied'));
  },
  async recover() {
    const pass = readPass('r');
    if (!pass) return;
    try {
      await invoke('recover', { recovery: document.getElementById('rkey').value, new: pass });
      S.boot = await invoke('boot');
      enterMain();
    } catch (e) { document.getElementById('rerr').textContent = t('wrongRecovery'); }
  },
  async suggestPass(el) {
    const prefix = el.dataset.prefix;
    const phrase = await invoke('suggest_passphrase', { lang: LANG });
    for (const n of ['1', '2']) {
      const input = document.getElementById(prefix + n);
      input.value = phrase;
      input.type = 'text';
    }
    if (prefix === 'c') checkCreate(); else readPass(prefix);
  },
  peek(el) {
    const input = document.getElementById(el.dataset.for);
    input.type = input.type === 'password' ? 'text' : 'password';
    el.innerHTML = icon(input.type === 'password' ? 'eye' : 'eyeOff');
    input.focus();
  },
  group(el) { S.group = el.dataset.group; S.viewing = false; S.renamingFolder = false; renderRail(); renderList(); renderDetail(); },
  newFolder() { S.addingFolder = true; renderRail(); document.getElementById('foldername').focus(); },
  renameFolder() { S.renamingFolder = true; renderList(); document.getElementById('folderrename').select(); },
  async deleteFolder() {
    await invoke('folder_change', { from: S.group, to: '' });
    S.group = '*';
    await refresh();
    toast(t('folderDeleted'), { seconds: 4 });
  },
  select(el) { select(el.dataset.name); },
  async useSynced() {
    await flushDelete();
    await invoke('use_synced_vault');
    S.selected = null;
    S.note = null;
    start();
  },
  async approve(el) {
    await invoke('answer_approval', { id: Number(el.dataset.id), decision: el.dataset.decision });
    S.boot.config = (await invoke('boot')).config;
    showApprovals();
  },
  async restoreTrusted() {
    await invoke('restore_trusted');
    start();
  },
  async trustHeader() {
    await invoke('trust_header');
    start();
  },
  async settleReview() {
    const undo = [...document.querySelectorAll('#review-root [data-undo]:checked')].map((box) => box.dataset.undo);
    await invoke('settle_review', { undo });
    S.reviewShown = null;
    await refresh();
  },
  reviewLock() { doLock(); },
  async forgetAllowed() {
    await invoke('forget_allowed');
    cfg().agent_allowed = [];
    openSettings();
  },
  async vaultMenu() {
    if (document.getElementById('vaultmenu')) return renderVaultSwitch(null);
    renderVaultSwitch(await invoke('list_vaults'));
  },
  async switchVault(el) {
    await flushDelete();
    await openVault(await invoke('switch_vault', { file: el.dataset.file }));
  },
  kind(el) { S.kind = S.kind === el.dataset.kind ? '*' : el.dataset.kind; S.viewing = false; renderRail(); renderList(); renderDetail(); },
  setKind(el) { E.kind = el.dataset.kind; applyKind(); },
  backToList() { S.viewing = false; renderDetail(); },
  new: () => openEditor(null),
  edit: () => openEditor(S.items.find((i) => i.name === S.selected)),
  saveItem,
  closeSheet,
  reveal() {
    if (S.revealed?.name === S.selected) { S.revealed = null; renderDetail(); } else reveal(S.selected);
  },
  async copy(el) {
    let seconds;
    try {
      seconds = await invoke('copy', { name: S.selected, field: el.dataset.field });
    } catch (e) {
      return toast(String(e), { seconds: 5 });
    }
    el.classList.add('done');
    el.innerHTML = icon('check');
    setTimeout(() => { if (el.isConnected) { el.classList.remove('done'); el.innerHTML = icon('copy'); } }, 1400);
    seconds ? toast(t('copiedSecret', seconds), { seconds }) : toast(t('copied'));
  },
  openUrl() {
    const url = S.items.find((i) => i.name === S.selected).url;
    invoke('open_url', { url: /^https?:\/\//.test(url) ? url : 'https://' + url });
  },
  async remove() {
    await flushDelete();
    const item = S.items.find((i) => i.name === S.selected);
    S.pendingDelete = { name: item.name, timer: setTimeout(flushDelete, 6000) };
    S.selected = null;
    S.viewing = false;
    await refresh();
    toast(t('removed', item.title || item.name), {
      seconds: 6,
      action: { label: t('undo'), run: async () => { clearTimeout(S.pendingDelete?.timer); S.pendingDelete = null; S.selected = item.name; await refresh(); } },
    });
  },
  async gen() {
    E.gen = true;
    document.getElementById('genbox').hidden = false;
    await regenerate();
  },
  async genSymbols(el) {
    E.recipe.symbols = !E.recipe.symbols;
    el.setAttribute('aria-checked', E.recipe.symbols);
    await regenerate();
  },
  toggleSecret(el) {
    E.secret = !E.secret;
    el.setAttribute('aria-checked', !E.secret);
    applyKind();
  },
  async toggleAgent() {
    await savePrefs({ agent_access: !cfg().agent_access });
    renderRail();
    if (S.sheet === 'settings') openSettings();
  },
  activity: openActivity,
  settings: () => { openSettings(); showImportUndo(); },
  async importPick() {
    const path = await invoke('pick_import_file');
    if (!path) return;
    try {
      openImport(await invoke('import_open', { path }));
    } catch (e) {
      const err = document.getElementById('imppickerr');
      if (err) err.textContent = t('importErr')[e] || String(e);
    }
  },
  checkAsk() { S.checking = S.selected; renderDetail(); },
  checkCancel() { S.checking = null; renderDetail(); },
  async checkGo(el) {
    const name = S.selected;
    el.disabled = true;
    el.textContent = t('checkRunning');
    let said;
    try {
      said = t('checkResult')[await invoke('verify_item', { name })];
    } catch (e) {
      said = t('checkResult')[e] || String(e);
    }
    S.checking = null;
    // A site that cannot be tested here: the person is asked instead.
    if (said === t('checkResult').unsupported) S.manual = name;
    await refresh();
    toast(said, { seconds: 7 });
  },
  async markChecked(el) {
    await invoke('mark_checked', { name: S.selected, result: el.dataset.result });
    S.manual = null;
    await refresh();
  },
  async importOnePassword(el) {
    const err = document.getElementById('imppickerr');
    err.textContent = t('importOpWait');
    el.disabled = true;
    try {
      openImport(await invoke('import_onepassword', { item: null }));
    } catch (e) {
      el.disabled = false;
      if (document.getElementById('imppickerr')) document.getElementById('imppickerr').textContent = t('importErr')[e] || String(e);
    }
  },
  async importApply(el) {
    el.disabled = true;
    try {
      const done = await invoke('import_apply', { decision: { picks: I.picks, delete_file: !I.keep, earlier_label: t('importEarlier') } });
      I.plan = null;
      closeSheet();
      await refresh();
      const text = t('importDone', done.added) + (done.file_deleted ? ` ${t('importFileGone')}` : done.file_kept ? ` ${t('importFileKept')}` : '');
      toast(text, { seconds: done.file_kept ? 12 : 8, action: done.added ? { label: t('undo'), run: () => ACT.importUndo() } : undefined });
    } catch (e) {
      document.getElementById('imperr').textContent = t('importErr')[e] || String(e);
      el.disabled = false;
    }
  },
  async importUndo() {
    try {
      const n = await invoke('import_undo');
      await refresh();
      if (S.sheet === 'settings') showImportUndo();
      toast(t('importUndone', n), { seconds: 4 });
    } catch (e) {
      toast(t('importErr')[e] || String(e), { seconds: 5 });
    }
  },
  lock: doLock,
  async pref(el) {
    const raw = el.dataset.value;
    await savePrefs({ [el.dataset.key]: raw });
    await enterMain();
    openSettings();
  },
  showChangePass() {
    openSettings(`<div class="field"><label for="pcur">${t('currentPassphrase')}</label><input class="input" id="pcur" type="password" autocomplete="off" autofocus></div>
      ${passFields('p', t('newPassphrase'))}<div class="error" id="perr"></div>
      <div class="input-row"><button class="btn primary" data-act="changePass">${t('save')}</button><button class="btn ghost" data-act="settings">${t('cancel')}</button></div>`);
  },
  async changePass(el) {
    const pass = readPass('p');
    if (!pass) return;
    el.disabled = true;
    try {
      await invoke('change_passphrase', { current: document.getElementById('pcur').value, new: pass });
      openSettings();
      toast(t('passphraseChanged'));
    } catch (e) { document.getElementById('perr').textContent = e === 'wrong' ? t('wrong') : String(e); el.disabled = false; }
  },
  showRecoveryAsk() {
    openSettings(`<div class="field"><label for="pcur">${t('currentPassphrase')}</label><input class="input" id="pcur" type="password" autocomplete="off" autofocus></div>
      <div class="error" id="perr"></div>
      <div class="input-row"><button class="btn primary" data-act="showRecovery">${t('showRecovery')}</button><button class="btn ghost" data-act="settings">${t('cancel')}</button></div>`);
  },
  async showRecovery(el) {
    el.disabled = true;
    try {
      const key = await invoke('recovery_key', { passphrase: document.getElementById('pcur').value, lang: LANG });
      openSettings(`${wordsBox(key)}<div class="hint">${t('recoveryBody')}</div>
        <div class="input-row"><button class="btn" data-act="copyKit">${icon('copy', 16)} ${t('copy')}</button><button class="btn ghost" data-act="settings">${t('hide')}</button></div>`);
    } catch (e) { document.getElementById('perr').textContent = t('wrong'); el.disabled = false; }
  },
};

document.addEventListener('click', (ev) => {
  if (document.getElementById('vaultmenu') && !ev.target.closest('#vaultswitch')) renderVaultSwitch(null);
  const el = ev.target.closest('[data-act]');
  if (el && ACT[el.dataset.act]) ACT[el.dataset.act](el, ev);
});

document.addEventListener('submit', async (ev) => {
  ev.preventDefault();
  if (ev.target.dataset.form === 'newFolder' || ev.target.dataset.form === 'renameFolder') {
    const creating = ev.target.dataset.form === 'newFolder';
    const name = document.getElementById(creating ? 'foldername' : 'folderrename').value.trim();
    S.addingFolder = false;
    S.renamingFolder = false;
    if (name && (creating || name !== S.group)) {
      try {
        await invoke('folder_change', { from: creating ? '' : S.group, to: name });
        S.group = name;
      } catch (e) { toast(e === 'exists' ? t('folderExists') : e === 'changed_outside' ? t('changedOutside') : String(e), { seconds: 4 }); }
    }
    return refresh();
  }
  if (ev.target.dataset.form === 'newVault') {
    const name = document.getElementById('newvaultname').value.trim();
    if (!name) return;
    await flushDelete();
    return openVault(await invoke('new_vault', { name }));
  }
  if (ev.target.dataset.form !== 'unlock') return;
  const input = document.getElementById('pass');
  const button = document.getElementById('ugo');
  if (!input.value) return;
  button.disabled = true;
  const gateEl = document.querySelector('.gate');
  button.textContent = t('opening');
  startChains(gateEl);
  try {
    await invoke('unlock', { passphrase: input.value });
    S.boot = await invoke('boot');
    await openingFx(gateEl);
    enterMain();
  } catch (e) {
    stopChains();
    // The file was swapped for one with another key: say so instead of "wrong".
    if (e === 'replaced') return start();
    button.textContent = t('unlock');
    const crest = gateEl.querySelector('.crest');
    crest?.classList.add('jolt');
    setTimeout(() => crest?.classList.remove('jolt'), 360);
    button.disabled = false;
    document.getElementById('lerr').textContent = e === 'wrong' ? t('wrong') : String(e);
    input.classList.add('bad', 'shake');
    input.select();
    setTimeout(() => input.classList.remove('shake'), 320);
  }
});

document.addEventListener('input', async (ev) => {
  const kind = ev.target.dataset.in;
  if (kind === 'pass') {
    const prefix = ev.target.id[0];
    if (prefix === 'c') checkCreate(); else readPass(prefix);
  } else if (kind === 'kept') {
    document.getElementById('kgo').disabled = !ev.target.checked;
  } else if (kind === 'query') {
    S.query = ev.target.value;
    renderList();
  } else if (kind === 'etitle' && !E.nameTouched) {
    const title = ev.target.value;
    const name = await invoke('suggest_name', { title });
    if (document.getElementById('etitle')?.value === title) document.getElementById('ename').value = name;
  } else if (kind === 'enote') {
    E.noteTouched = true;
  } else if (kind === 'ename') {
    E.nameTouched = true;
    const pos = ev.target.selectionStart;
    ev.target.value = ev.target.value.toUpperCase().replace(/[^A-Z0-9_]/g, '_');
    ev.target.setSelectionRange(pos, pos);
  } else if (kind === 'gen') {
    E.recipe.length = Number(ev.target.value);
    document.getElementById('glenout').textContent = ev.target.value;
    regenerate();
  }
});

document.addEventListener('change', async (ev) => {
  if (ev.target.dataset.in === 'pref') await savePrefs({ [ev.target.dataset.key]: Number.isNaN(Number(ev.target.value)) ? ev.target.value : Number(ev.target.value) });
  if (ev.target.dataset.in === 'importTick') {
    const i = Number(ev.target.dataset.i);
    I.picks[i] = !ev.target.checked ? LEFT_OUT : I.plan.groups[i].decided ? 0 : NEEDS_CHOICE;
    renderImport();
  }
  if (ev.target.dataset.in === 'importChoice') { I.picks[Number(ev.target.dataset.i)] = Number(ev.target.value); renderImport(); }
  if (ev.target.dataset.in === 'importKeep') I.keep = !ev.target.checked;
  if (ev.target.dataset.in === 'kindfilter') { S.kind = ev.target.value; S.viewing = false; renderList(); renderDetail(); }
});

document.addEventListener('keydown', (ev) => {
  S.lastActive = Date.now();
  if (S.boot?.stage !== 'unlocked') return;
  const typing = /INPUT|TEXTAREA|SELECT/.test(document.activeElement.tagName);
  const mod = ev.ctrlKey || ev.metaKey;
  if (ev.key === 'Escape') {
    if (S.sheet) return closeSheet();
    if (S.addingFolder || S.renamingFolder) { S.addingFolder = false; S.renamingFolder = false; renderRail(); return renderList(); }
    if (S.query) { S.query = ''; document.getElementById('q').value = ''; renderList(); }
    document.activeElement.blur();
  } else if (S.sheet) {
    if (mod && ev.key === 'Enter' && S.sheet === 'editor') saveItem();
  } else if ((mod && ev.key.toLowerCase() === 'k') || (ev.key === '/' && !typing)) {
    ev.preventDefault();
    document.getElementById('q').select();
  } else if (mod && ev.key.toLowerCase() === 'n') {
    ev.preventDefault();
    openEditor(null);
  } else if (mod && ev.key.toLowerCase() === 'l') {
    ev.preventDefault();
    doLock();
  } else if ((ev.key === 'ArrowDown' || ev.key === 'ArrowUp') && (!typing || document.activeElement.id === 'q')) {
    ev.preventDefault();
    const items = visibleItems();
    if (!items.length) return;
    const at = items.findIndex((i) => i.name === S.selected);
    const next = items[Math.max(0, Math.min(items.length - 1, at + (ev.key === 'ArrowDown' ? 1 : -1)))];
    select(next.name, false);
    document.querySelector('.row[aria-selected="true"]')?.scrollIntoView({ block: 'nearest' });
  }
});

document.addEventListener('pointerdown', () => { S.lastActive = Date.now(); });
document.addEventListener('contextmenu', (ev) => { if (TAURI && !/INPUT|TEXTAREA/.test(ev.target.tagName)) ev.preventDefault(); });

setInterval(() => {
  const minutes = S.boot?.config.autolock_minutes;
  if (S.boot?.stage === 'unlocked' && minutes > 0 && Date.now() - S.lastActive > minutes * 60000) doLock();
}, 5000);

// A file changed outside the window is noticed within a few seconds.
setInterval(() => { if (S.boot?.stage === 'unlocked') showReview(); }, 3000);

window.addEventListener('focus', () => { if (S.boot?.stage === 'unlocked' && !S.sheet) refresh(); });

// A value requested from the terminal (`fox set NAME`).
async function checkAsk() {
  if (S.boot?.stage !== 'unlocked') return;
  const ask = await invoke('take_ask');
  if (!ask) return;
  await refresh();
  const existing = S.items.find((i) => i.name === ask.name);
  if (existing) select(existing.name);
  openEditor(existing || null, ask);
}
if (TAURI) {
  TAURI.event.listen('ask', checkAsk);
  TAURI.event.listen('approve', showApprovals);
  TAURI.event.listen('import', checkImport);
  TAURI.event.listen('sync', async () => {
    if (!S.boot) return;
    S.boot.sync = await invoke('sync_status');
    if (S.boot.stage !== 'unlocked') return;
    if (S.boot.sync.state !== 'syncing' && !S.sheet) await refresh(); else renderRail();
    if (S.sheet === 'settings' && !document.getElementById('ghtoken')?.value && !document.getElementById('pcur')) openSettings();
  });
  // Something was done through the fox command: the record of it, and the list it may have changed.
  TAURI.event.listen('activity', () => {
    if (S.sheet === 'activity') openActivity();
    else if (S.boot?.stage === 'unlocked' && !S.sheet) refresh();
  });
}

start().then(async () => {
  if (TAURI) return;
  // Browser preview: ?stage=unlocked&select=NAME&show=1&sheet=new|edit|activity|settings
  const p = new URLSearchParams(location.search);
  if (S.boot.stage !== 'unlocked') {
    if (p.get('screen') === 'welcome') screenWelcome();
    if (p.get('screen') === 'create') screenCreate();
    if (p.get('screen') === 'newdevice') screenRecover(true);
    if (p.get('screen') === 'github') screenGithub();
    if (p.get('screen') === 'kit') screenRecoveryKit(await invoke('recovery_key', {}));
    return;
  }
  if (p.get('select')) select(p.get('select'));
  if (p.get('show')) await reveal(p.get('select'));
  const sheet = p.get('sheet');
  if (sheet === 'new') openEditor(null);
  if (sheet === 'vaults') ACT.vaultMenu();
  if (sheet === 'approve') showApprovals();
  if (sheet === 'review') showReview();
  if (sheet === 'newnote') { openEditor(null); E.kind = 'note'; applyKind(); }
  if (sheet === 'edit') openEditor(S.items.find((i) => i.name === S.selected));
  if (sheet === 'activity') openActivity();
  if (sheet === 'settings') openSettings();
  if (sheet === 'import') openImport(await invoke('import_open', { path: 'passwords.csv' }));
});
