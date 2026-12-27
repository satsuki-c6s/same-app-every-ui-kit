// 開いた時に実際に届いた file を、vite と同じ gzip (node zlib の既定) で数える。node sizes.mjs <web> <check.json>
import fs from 'node:fs'; import zlib from 'node:zlib'; import path from 'node:path';
const [dir, chk] = process.argv.slice(2); const sent = Object.keys(JSON.parse(fs.readFileSync(chk)).sent); const g = {};
for (const u of sent) { const f = path.join(dir, u === '/' ? 'index.html' : u); if (!fs.existsSync(f)) continue; const b = fs.readFileSync(f); const k = { '.js': 'JS', '.wasm': 'wasm', '.ttf': '字体', '.html': 'HTML' }[path.extname(f)] ?? 'ほか'; g[k] ??= { files: 0, raw: 0, gzip: 0, br: 0 }; g[k].files++; g[k].raw += b.length; g[k].gzip += zlib.gzipSync(b).length; g[k].br += zlib.brotliCompressSync(b).length; }
const sum = Object.values(g).reduce((a, x) => ({ files: a.files + x.files, raw: a.raw + x.raw, gzip: a.gzip + x.gzip, br: a.br + x.br })); g['合計'] = sum;
for (const [k, v] of Object.entries(g)) console.log(k, v.files, 'raw', (v.raw / 1000).toFixed(2), 'gzip', (v.gzip / 1000).toFixed(2), 'brotli', (v.br / 1000).toFixed(2), 'kB'); fs.writeFileSync(path.join(path.dirname(chk), 'sizes.json'), JSON.stringify(g, null, 1));
