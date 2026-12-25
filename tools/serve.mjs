// Tiny static server for local work. It only reads.
import http from 'http'; import fs from 'fs'; import path from 'path';
const root = path.resolve(import.meta.dirname, '..'), T = { html: 'text/html', js: 'text/javascript', css: 'text/css', json: 'application/json', png: 'image/png', jpg: 'image/jpeg' };
http.createServer((q, s) => { let u; try { u = decodeURIComponent(q.url.split('?')[0]); } catch { s.statusCode = 400; return s.end(); }
  const f = path.join(root, u === '/' ? 'index.html' : u); if (!f.startsWith(root + path.sep) || !fs.existsSync(f) || fs.statSync(f).isDirectory()) { s.statusCode = 404; return s.end(); } s.setHeader('content-type', T[f.split('.').pop()] ?? 'application/octet-stream'); s.setHeader('cache-control', 'no-store'); fs.createReadStream(f).pipe(s); }).listen(8138, '127.0.0.1', () => console.log('http://localhost:8138'));
