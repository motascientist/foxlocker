// Stand-in for the Rust side when the page is opened in a browser
// (screenshots, UI tests). Every entry here is fictional.
const MOCK = (() => {
  const ago = (min) => new Date(Date.now() - min * 60000).toISOString().replace(/\.\d+Z$/, 'Z');
  const KINDS = { DNS_API_TOKEN: 'token', REGISTRY_TOKEN: 'token', PAYMENTS_SECRET_KEY: 'token', PAYMENTS_WEBHOOK_SECRET: 'token', RECOVERY_CODES: 'note' };
  const EXPIRES = { DNS_API_TOKEN: new Date(Date.now() + 12 * 86400000).toISOString().slice(0, 10), REGISTRY_TOKEN: '2027-06-30' };
  const CHECKED = { CLOUD_CONSOLE: ['2fa', 60 * 24 * 3], DESIGN_SUITE: ['ok', 60 * 24 * 12], SUPPORT_DESK: ['bad', 60 * 5], WORK_MAIL: ['ok', 60 * 24 * 40] };
  let items = [
    ['Mail', 'MAIL_WORK', 'Work mail', 'ana@northwind.example', 'https://mail.northwind.example', 'q7#Vd2mK!xP9s-Lw4nTz', 60 * 24 * 3, ''],
    ['Mail', 'MAIL_PERSONAL', 'Personal mail', 'ana.ribeiro@postbox.example', 'https://mail.google.com', 'Rk8=hB3v?Yw6nQ2e*Jt5', 60 * 24 * 40, 'Recovery codes are in the fireproof box.'],
    ['Infrastructure', 'CLOUD_CONSOLE', 'Cloud console', 'ops@northwind.example', 'https://console.cloud.google.com', 'Zp4-mN8@cX2w!Fv7gH3k', 55, 'Root account. MFA on the hardware key.'],
    ['Infrastructure', 'DATABASE_URL', 'Production database', 'app_rw', '', 'postgres://app_rw:T9wq2Lk8Vx@db.internal.example:5432/app', 60 * 5, ''],
    ['Infrastructure', 'DATABASE_HOST', 'Database host', '', '', 'db.internal.example', 60 * 24 * 90, '', false],
    ['Infrastructure', 'DNS_API_TOKEN', 'Cloudflare — DNS API', '', 'https://dash.cloudflare.com/profile/api-tokens', 'dnsk_3f9a7c1e5b8d2a6f4c0e9b7d', 60 * 24 * 12, 'Scope: edit zone northwind.example only.'],
    ['Infrastructure', 'REGISTRY_TOKEN', 'Docker Hub — CI token', 'ci-bot', 'https://hub.docker.com', 'rgt_8Hq2Lm5Nx7Pv3Rz9Tb4Wc6Yd', 60 * 24 * 2, ''],
    ['Payments', 'PAYMENTS_SECRET_KEY', 'Stripe — live key', '', 'https://dashboard.stripe.com', 'sk_live_51Nq8fK2mVx7Tz3Rb9Wd', 60 * 24 * 21, 'Rotate every quarter.'],
    ['Payments', 'PAYMENTS_WEBHOOK_SECRET', 'Stripe — webhook', '', '', 'whsec_a8Kd92mXq7Lp3Vt6Rz', 60 * 24 * 21, ''],
    ['Payments', 'BANK_PORTAL', 'Business bank', 'northwind-admin', 'https://bank.example/business', 'M2k!x8Qv-Lp5nR7w=Tz3', 60 * 24 * 7, ''],
    ['Tools', 'DESIGN_SUITE', 'Figma', 'ana@northwind.example', 'https://www.figma.com', 'Hv6?nB2k*Wq9mX4c!Lp7', 60 * 24 * 60, ''],
    ['Tools', 'ANALYTICS', 'Analytics', 'ana@northwind.example', 'https://analytics.example', 'Jt5-eQ2n=Yw6vB3h?Rk8', 60 * 24 * 15, ''],
    ['Tools', 'SUPPORT_DESK', 'Support desk', 'ana@northwind.example', 'https://northwind.desk.example', 'Xc2@mN8p-Zw4Fv7!gH3k', 60 * 24 * 33, ''],
    ['Infrastructure', 'ANALYTICS_WAREHOUSE_READONLY_SERVICE_USER', 'ANALYTICS_WAREHOUSE_READONLY_SERVICE_USER', '', '', 'svc_readonly_7', 60 * 2, ''],
    ['', 'WIFI_OFFICE', 'Office Wi-Fi', 'Northwind-5G', '', 'copper-lantern-orbit-42', 60 * 24 * 120, ''],
      ['', 'RECOVERY_CODES', 'Cloud console — recovery codes', '', '', '4821 9930\n7716 0254\n3390 1187\n\nPrinted copy in the fireproof box.', 60 * 24 * 9, ''],
  ].map(([group, name, title, user, url, value, min, note, sealed = true]) => ({ group, name, title, user, url, value, updated: ago(min), note, sealed, kind: KINDS[name] || '', expires: EXPIRES[name] || '', checked: CHECKED[name] ? `${CHECKED[name][0]} ${ago(CHECKED[name][1])}` : '' }));

  let stage = new URLSearchParams(location.search).get('stage') || 'locked';
  const config = { lang: new URLSearchParams(location.search).get('lang') || '', theme: new URLSearchParams(location.search).get('theme') || 'system', autolock_minutes: 5, clipboard_seconds: 30, unlock_fx: 'full', agent_access: true, agent_allowed: ['x'], vault_path: 'D:\\Drive\\vault.fox.env' };
  const activity = [
    { time: ago(4), kind: 'run', command: 'python scripts/sync_invoices.py', names: ['PAYMENTS_SECRET_KEY', 'DATABASE_URL'], allowed: true },
    { time: ago(52), kind: 'run', command: 'node deploy.mjs --env production', names: ['REGISTRY_TOKEN', 'CLOUD_CONSOLE', 'DNS_API_TOKEN'], allowed: true },
    { time: ago(60 * 3), kind: 'ask', command: '', names: ['DNS_API_TOKEN'], allowed: true },
    { time: ago(60 * 20), kind: 'run', command: 'python scripts/backup.py', names: [], allowed: false },
  ];
  const info = ({ value, ...rest }) => rest;
  const pool = 'abcdefghijkmnopqrstuvwxyzABCDEFGHJKLMNPQRSTUVWXYZ';

  const api = {
    boot: () => ({ stage, vault_path: config.vault_path, vault_name: '', header_changed: false, review: false, first_seal: false, can_restore: true, synced_elsewhere: false, config, version: '0.3.0', sync: { enabled: true, state: 'ok', error: '', repo: 'ana/vault' } }),
    note_of: ({ name }) => items.find((i) => i.name === name)?.note || '',
    use_synced_vault: () => api.boot(),
    import_open: () => ({ file: 'passwords.csv', format: 'browser', by_command: false, has_file: true, keep_file: false, no_password: 2, other_kinds: 0, groups: [
      { title: 'Personal mail', user: 'ana.ribeiro@postbox.example', host: 'postbox.example', folder: '', exists: true, decided: true, repeats: 0, candidates: [{ date: '', length: 18 }] },
      { title: 'Streaming', user: 'ana.ribeiro@postbox.example', host: 'stream.example', folder: '', exists: false, decided: true, repeats: 2, candidates: [{ date: '', length: 16 }] },
      { title: 'Online shop', user: 'ana', host: 'shop.example', folder: '', exists: false, decided: false, repeats: 1, candidates: [{ date: '', length: 12 }, { date: '', length: 9 }, { date: '', length: 14 }] },
      { title: 'Airline', user: 'ana.ribeiro@postbox.example', host: 'fly.example', folder: '', exists: false, decided: true, repeats: 0, candidates: [{ date: '2026-09-14', length: 20 }, { date: '2024-02-03', length: 10 }] },
      { title: 'Power company', user: '10293847', host: 'power.example', folder: '', exists: false, decided: true, repeats: 0, candidates: [{ date: '', length: 11 }] },
      { title: 'Library', user: 'ana.r', host: 'library.example', folder: '', exists: false, decided: true, repeats: 0, candidates: [{ date: '', length: 8 }] },
    ] }),
    verify_item: () => 'ok',
    mark_checked: () => {},
    import_pending: () => null,
    import_cancel: () => {},
    import_apply: () => ({ added: 4, left_out: 2, file_deleted: true, file_kept: false }),
    import_undoable: () => 0,
    import_undo: () => 4,
    pick_import_file: () => 'passwords.csv',
    pending_approvals: () => (new URLSearchParams(location.search).get('sheet') === 'approve' ? [{ id: 1, kind: 'run', command: 'python scripts/sync_invoices.py --month 2026-12', program: 'C:\\Python313\\python.exe', cwd: 'D:\\work\\invoices', names: ['PAYMENTS_SECRET_KEY', 'DATABASE_URL'], env: [] }] : []),
    answer_approval: () => {},
    forget_allowed: () => {},
    pending_review: () => (new URLSearchParams(location.search).get('sheet') === 'review' ? { findings: [
      { name: 'DATABASE_URL', title: 'Production database', change: 'changed', can_undo: true },
      { name: 'NEW_API_TOKEN', title: '', change: 'added', can_undo: true },
      { name: 'OLD_MAIL_PASSWORD', title: 'Mail — support', change: 'removed', can_undo: true },
    ], rollback: false, unexplained: false, first_seal: false, stale: true } : null),
    settle_review: () => {},
    list_folders: () => ['Diary', 'Teachings'],
    folder_change: () => {},
    list_vaults: () => [
      { file: 'vault.fox.env', name: '', items: items.length, current: true },
      { file: 'api-keys.fox.env', name: 'API keys', items: 9, current: false },
      { file: 'diary.fox.env', name: 'Diary', items: 31, current: false },
    ],
    switch_vault: () => api.boot(),
    new_vault: () => api.boot(),
    sync_status: () => ({ enabled: true, state: 'ok', error: '', repo: 'ana/vault' }),
    sync_now: () => {},
    github_connect: () => ({ outcome: 'moved', path: '' }),
    pick_new_vault: () => 'D:\\Drive\\vault.fox.env',
    pick_existing_vault: () => 'D:\\Drive\\vault.fox.env',
    create_vault: () => { stage = 'unlocked'; items = []; return 'legal winner thank year wave sausage worth useful legal winner thank year wave sausage worth useful legal winner thank year wave sausage worth title'; },
    open_vault: () => { stage = 'locked'; return api.boot(); },
    unlock: ({ passphrase }) => { if (passphrase !== 'demo') throw 'wrong'; stage = 'unlocked'; },
    lock_vault: () => { stage = 'locked'; },
    list: () => items.map(info),
    reveal: ({ name }) => items.find((i) => i.name === name).value,
    copy: ({ name, field }) => (field === 'value' && items.find((i) => i.name === name).sealed ? config.clipboard_seconds : 0),
    copy_text: () => {},
    save_item: ({ form }) => {
      if (!/^[A-Z_][A-Z0-9_]*$/.test(form.name)) throw 'invalid_name';
      const current = items.find((i) => i.name === form.original);
      if (form.name !== form.original && items.some((i) => i.name === form.name)) throw 'duplicate';
      const next = { ...(current || {}), ...form, sealed: form.secret, value: form.value ?? current?.value ?? '', updated: new Date().toISOString() };
      if (current) items[items.indexOf(current)] = next; else items.push(next);
    },
    delete_item: ({ name }) => { items = items.filter((i) => i.name !== name); },
    generate: ({ recipe }) => {
      const chars = pool + (recipe.digits ? '23456789' : '') + (recipe.symbols ? '!@#$%&*-_=+?' : '');
      const bytes = crypto.getRandomValues(new Uint32Array(recipe.length));
      return Array.from(bytes, (b) => chars[b % chars.length]).join('');
    },
    suggest_passphrase: () => 'copper lantern orbit velvet thunder maple',
    suggest_name: ({ title }) => title.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toUpperCase().replace(/[^A-Z0-9]+/g, '_').replace(/^_+|_+$/g, ''),
    set_prefs: ({ prefs }) => Object.assign(config, prefs),
    change_passphrase: () => {},
    recovery_key: () => 'legal winner thank year wave sausage worth useful legal winner thank year wave sausage worth useful legal winner thank year wave sausage worth title',
    recover: () => { stage = 'unlocked'; },
    activity: () => activity,
    take_ask: () => null,
    open_url: () => {},
  };
  return async (command, args = {}) => api[command](args);
})();
