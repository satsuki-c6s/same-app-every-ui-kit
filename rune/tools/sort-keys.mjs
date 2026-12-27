// Rune のブラウザ版の 9 要件と、読み上げ・キーボードを見る。前の回の measure-a11y.mts と同じ決まりで、画面の探し方だけ Rune に合わせた物。
// node rune-check.mjs <web のフォルダ> <出力>
import http from 'node:http'; import fs from 'node:fs'; import path from 'node:path'; import { createRequire } from 'node:module';
const require = createRequire(process.env.UIKIT_DIR ?? import.meta.url); const { chromium } = require('playwright'); const { AxeBuilder } = require('@axe-core/playwright');
const [dir, out] = process.argv.slice(2); fs.mkdirSync(out, { recursive: true });
const T = { '.html': 'text/html', '.js': 'text/javascript', '.wasm': 'application/wasm', '.json': 'application/json', '.ttf': 'font/ttf' };
const srv = http.createServer((q, r) => { const u = q.url.split('?')[0]; const p = path.join(dir, u === '/' ? 'index.html' : u); if (!fs.existsSync(p)) { r.writeHead(404); return r.end(); } r.writeHead(200, { 'content-type': T[path.extname(p)] || 'application/octet-stream' }); fs.createReadStream(p).pipe(r); }).listen(0, '127.0.0.1');
await new Promise((r) => srv.on('listening', r));
const b = await chromium.launch(); const ctx = await b.newContext({ viewport: { width: 1920, height: 1080 }, deviceScaleFactor: 1 }); const pg = await ctx.newPage();
const res = { req: {}, a11y: {}, log: [], sent: {} }; let n = 0;
pg.on('pageerror', (e) => res.log.push(String(e).slice(0, 200)));
pg.on('response', async (r) => { if (r.url().startsWith('http://127')) res.sent[new URL(r.url()).pathname] = r.status(); });
const W = 1200; const wait = (ms = W) => pg.waitForTimeout(ms);
const shot = async (name) => { await pg.screenshot({ path: `${out}/${String(++n).padStart(2, '0')}-${name}.png` }); };
const M = '[data-rune-a11y] ';
const click = async (l, o = {}) => { const x = await l.first().boundingBox({ timeout: 5000 }); await pg.mouse.click(x.x + x.width / 2, x.y + x.height / 2, o); await wait(); };
const open = async () => { await pg.goto(`http://127.0.0.1:${srv.address().port}/`, { waitUntil: 'load' }); await pg.waitForSelector(`${M}[role="grid"]`, { state: 'attached', timeout: 60000 }); await wait(2500); };
const all = () => pg.evaluate((m) => { const t = document.querySelector(m.trim()); return t ? t.textContent + '\n' + [...t.querySelectorAll('[aria-label]')].map((e) => e.getAttribute('aria-label')).join('\n') : ''; }, M);
// 焦点: Rune は canvas に焦点を置いたまま、aria-activedescendant で今の部品を示す (WEB.md 514)
const active = () => pg.evaluate(() => { let e = document.activeElement; const id = e?.getAttribute('aria-activedescendant'); if (id) e = document.getElementById(id) ?? e; return { role: e?.getAttribute('role') ?? e?.tagName.toLowerCase(), label: e?.getAttribute('aria-label'), text: (e?.getAttribute('aria-label') || e?.textContent || '').trim().slice(0, 40), inDialog: !!e?.closest('dialog,[role="dialog"]'), body: !e || e === document.body }; });
const rows = () => pg.evaluate(() => [...document.querySelectorAll('[data-rune-a11y] [role="row"]')].map((r) => r.querySelector('[role="gridcell"]')?.textContent).filter(Boolean));
const summary = async () => (await all()).match(/\d+ 件中 \d+ 件を表示/)?.[0] ?? '';
const dlg = () => pg.locator(`${M}[role="dialog"], ${M}dialog`).count();
const axe = async () => { const r = await new AxeBuilder({ page: pg }).analyze(); return { count: r.violations.length, rules: r.violations.map((v) => `${v.id}(${v.nodes.length})`) }; };
const step = async (k, f) => { try { res.req[k] = await f(); } catch (e) { res.req[k] = { ok: false, error: String(e).slice(0, 240) }; await shot(`${k}-error`).catch(() => {}); } console.log(k, JSON.stringify(res.req[k])); };
const role = (r, name) => typeof name === 'string' ? pg.locator(`${M}[role="${r}"][aria-label="${name}"]`).or(pg.locator(`${M}[role="${r}"]`).filter({ hasText: new RegExp(`^\\s*${name}\\s*$`) })) : pg.locator(`${M}[role="${r}"]`).filter(name ? { hasText: name } : {});
const btn = (name) => pg.locator(`${M}button`).filter({ hasText: name });

// 列の並べ替えをキーだけでできるか。表に焦点を置き、キーを 1 つずつ押して、並びの目印 (aria-sort) と行の順が変わるかを見る。マウスは使わない。
const st = async () => pg.evaluate(() => ({ sort: [...document.querySelectorAll('[data-rune-a11y] [role="columnheader"]')].map((e) => `${(e.getAttribute('aria-label') || e.textContent).trim()}=${e.getAttribute('aria-sort')}`).join(' '), first: [...document.querySelectorAll('[data-rune-a11y] [role="row"]')].map((r) => r.querySelector('[role="gridcell"]')?.textContent).filter(Boolean).slice(0, 2).join(',') }));
const toGrid = async () => { for (let i = 0; i < 14 && (await active()).role !== 'grid'; i++) { await pg.keyboard.press('Tab'); await wait(80); } return (await active()).role; };
const seqs = [['Enter'], ['Space'], ['ArrowUp', 'Enter'], ['Home', 'ArrowUp', 'Enter'], ['Home', 'ArrowUp', 'Space'], ['ArrowLeft', 'Enter'], ['ArrowRight', 'Enter'], ['ArrowRight', 'Space'], ['Shift+Enter'], ['Control+Enter'], ['Alt+ArrowUp'], ['Alt+ArrowDown'], ['Control+ArrowUp', 'Enter'], ['Control+ArrowUp', 'Space'], ['Shift+Tab', 'Enter'], ['F2'], ['F6', 'Enter'], ['s'], ['Shift+F10']];
const outp = [];
for (const q of seqs) { await open(); const r = await toGrid(); const a = await st(); for (const k of q) { await pg.keyboard.press(k); await wait(250); } await wait(500); const z = await st(); const d = await dlg(); outp.push({ keys: q.join(' > '), focus: r, changed: a.sort !== z.sort || a.first !== z.first, dialog: d, sort: z.sort, first: z.first, now: (await active()).role }); console.log(JSON.stringify(outp.at(-1))); }
// 比べる物: マウスで列名を押した時は変わるか (この見方で変化が拾えるかの確かめ)
await open(); const a0 = await st(); await click(role('columnheader', 'リポジトリ')); const z0 = await st(); outp.push({ keys: 'マウスで列名', changed: a0.sort !== z0.sort || a0.first !== z0.first, sort: z0.sort, first: z0.first }); console.log(JSON.stringify(outp.at(-1)));
fs.writeFileSync(`${out}/sort-keys.json`, JSON.stringify(outp, null, 1)); await b.close(); srv.close();
