import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import request from 'supertest';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { PROTOCOL_VERSION } from '@stargate/shared';
import { loadConfig } from '../src/config.js';
import { fakeWebBuild, testApp } from './helpers.js';

let web: ReturnType<typeof fakeWebBuild>;
beforeAll(() => {
  web = fakeWebBuild();
});
afterAll(() => web.remove());

const app = () => testApp({ config: { webDir: web.dir } }).app;

describe('api', () => {
  it('answers the health check with the protocol version', async () => {
    const res = await request(app()).get('/api/health');
    expect(res.status).toBe(200);
    expect(res.body).toEqual({ ok: true, protocol: PROTOCOL_VERSION });
  });

  it("gives the legal page's contact address from the settings, or none", async () => {
    expect((await request(app()).get('/api/contact')).body).toEqual({ email: null });
    const withEmail = testApp({ config: { webDir: web.dir, contactEmail: 'someone@example.com' } }).app;
    expect((await request(withEmail).get('/api/contact')).body).toEqual({ email: 'someone@example.com' });
  });

  it('reads the contact address from CONTACT_EMAIL, refusing one that is not an address', () => {
    expect(loadConfig({}).contactEmail).toBeNull();
    expect(loadConfig({ CONTACT_EMAIL: ' someone@example.com ' }).contactEmail).toBe('someone@example.com');
    expect(() => loadConfig({ CONTACT_EMAIL: 'not an address' })).toThrow(/CONTACT_EMAIL/);
  });

  it('answers unknown API routes with a JSON 404, not the page', async () => {
    const res = await request(app()).get('/api/nope');
    expect(res.status).toBe(404);
    expect(res.body.error.code).toBe('not_found');
  });

  it('refuses bad JSON without a stack trace', async () => {
    const res = await request(app()).post('/api/health').set('Content-Type', 'application/json').send('{bad');
    expect(res.status).toBe(400);
    expect(JSON.stringify(res.body)).not.toContain('at ');
  });
});

describe('web app', () => {
  it('serves the page for any other address, never cached', async () => {
    const res = await request(app()).get('/login');
    expect(res.status).toBe(200);
    expect(res.text).toContain('<title>Stargate</title>');
    expect(res.headers['cache-control']).toBe('no-cache');
  });

  it('keeps hashed assets for a year', async () => {
    const res = await request(app()).get('/assets/app-abc123.js');
    expect(res.status).toBe(200);
    expect(res.headers['cache-control']).toContain('immutable');
  });

  it('answers a missing asset with 404 instead of the page', async () => {
    const res = await request(app()).get('/assets/gone.js');
    expect(res.status).toBe(404);
  });

  it('says when the web app is not built', async () => {
    const res = await request(testApp({ config: { webDir: path.join(web.dir, 'missing') } }).app).get('/play');
    expect(res.status).toBe(404);
    expect(res.body.error.code).toBe('no_web_build');
  });
});

describe('security headers', () => {
  it('sends a strict CSP and hides Express', async () => {
    const res = await request(app()).get('/api/health');
    const csp = res.headers['content-security-policy'];
    expect(csp).toContain("default-src 'self'");
    expect(csp).toContain("script-src 'self'");
    expect(csp).toContain("frame-ancestors 'none'");
    expect(csp).not.toContain('unsafe');
    expect(res.headers['x-powered-by']).toBeUndefined();
  });

  it('lets no page be in a frame, and WebAssembly run in the 3D game alone, which shares its memory with its threads', async () => {
    // (One server for all it asks: ten, each made anew, came near the test's five seconds.)
    const one = app();
    for (const path of ['/', '/play', '/viewer', '/tools/sound', '/tools', '/tools/cameras', '/api/health']) expect((await request(one).get(path)).headers['content-security-policy'], path).toContain("frame-ancestors 'none'");
    const { headers } = await request(one).get('/tools/camera?seed=1700000107');
    const { headers: code } = await request(one).get('/assets/tools/galaxy/hand.js');
    const { headers: game } = await request(one).get('/play');
    for (const h of [headers, code]) {
      expect(h['content-security-policy']).toBe(game['content-security-policy']!.replace("script-src 'self'", "script-src 'self' 'wasm-unsafe-eval'"));
      expect([h['cross-origin-opener-policy'], h['cross-origin-embedder-policy']]).toEqual(['same-origin', 'require-corp']);
    }
    expect(game['cross-origin-embedder-policy']).toBeUndefined();
  });
});

describe('config', () => {
  it('marks cookies Secure in production unless told otherwise', async () => {
    const { loadConfig } = await import('../src/config.js');
    expect(loadConfig({}).cookieSecure).toBe(false);
    expect(loadConfig({ NODE_ENV: 'production' }).cookieSecure).toBe(true);
    expect(loadConfig({ NODE_ENV: 'production', COOKIE_SECURE: '0' }).cookieSecure).toBe(false);
    expect(loadConfig({ COOKIE_SECURE: '1' }).cookieSecure).toBe(true);
    expect(loadConfig({}).startPlanetId).toBe(1);
  });
});

describe('the Android app (Digital Asset Links)', () => {
  const key = 'AB:CD:EF:01:23:45:67:89:AB:CD:EF:01:23:45:67:89:AB:CD:EF:01:23:45:67:89:AB:CD:EF:01:23:45:67:89';

  it('names the app and its signing keys at /.well-known/assetlinks.json, so Chrome shows it full screen', async () => {
    const { app } = testApp({ config: { android: { package: 'fr.tibuntu.stargate', certFingerprints: [key] } } });
    const res = await request(app).get('/.well-known/assetlinks.json');
    expect(res.status).toBe(200);
    expect(res.headers['content-type']).toMatch(/application\/json/);
    expect(res.body).toEqual([
      {
        relation: ['delegate_permission/common.handle_all_urls'],
        target: { namespace: 'android_app', package_name: 'fr.tibuntu.stargate', sha256_cert_fingerprints: [key] },
      },
    ]);
  });

  it('is not there (404, not the web page) when no key is configured', async () => {
    const { app } = testApp();
    const res = await request(app).get('/.well-known/assetlinks.json');
    expect(res.status).toBe(404);
    expect(res.body.error?.code ?? res.body.code).toBe('not_found');
  });

  it('reads the keys from the environment, in any case, comma or space separated, and refuses a bad one', async () => {
    const { loadConfig } = await import('../src/config.js');
    expect(loadConfig({}).android).toEqual({ package: 'fr.tibuntu.stargate', certFingerprints: [] });
    expect(loadConfig({ ANDROID_CERT_SHA256: `${key.toLowerCase()}, ${key}`, ANDROID_PACKAGE: 'x.y' }).android).toEqual({ package: 'x.y', certFingerprints: [key, key] });
    expect(() => loadConfig({ ANDROID_CERT_SHA256: 'AB:CD' })).toThrow(/ANDROID_CERT_SHA256/);
  });
});

describe("the friends' page", () => {
  const key = 'a key of this test';
  const list = { live: null, areas: [], cards: [] };
  const kept = fs.mkdtempSync(path.join(os.tmpdir(), 'friends-'));
  afterAll(() => fs.rmSync(kept, { recursive: true, force: true }));
  const site = () => testApp({ config: { webDir: web.dir, dataDir: kept, friendsKey: createHash('sha256').update(key).digest('hex') } }).app;

  it('is at /progress for whoever opens it, with no account, and is not there without its key', async () => {
    const on = site();
    const sent = await request(on).put('/progress/in/list').set('Authorization', `Bearer ${key}`).set('Content-Type', 'text/plain').send(JSON.stringify({ list }));
    expect(sent.body).toEqual({ cards: 0, gone: 0 });
    for (const at of ['/progress', '/progress/']) {
      const page = await request(on).get(at);
      expect([page.status, page.text.includes('/progress/page.js')]).toEqual([200, true]);
      expect(page.headers['x-robots-tag']).toContain('noindex');
      expect(page.headers['set-cookie']).toBeUndefined();
    }
    for (const file of ['page.js', 'page.css', 'icon.svg', 'ChakraPetch-Medium.ttf', 'list.json']) expect([file, (await request(on).get(`/progress/${file}`)).status]).toEqual([file, 200]);
    // The links of its first day.
    expect((await request(on).get(`/progress/${'L'.repeat(32)}/`)).headers.location).toBe('/progress');
    for (const wrong of ['/progress/in/have', '/progress/link.txt', '/progress/play']) {
      const res = await request(on).get(wrong);
      expect([wrong, res.status, res.text]).toEqual([wrong, 404, 'not found']);
    }
    expect((await request(on).get('/play')).text).toContain('<title>Stargate</title>');
    const none = await request(app()).get('/progress');
    expect([none.status, none.text]).toEqual([404, 'not found']);
  });

  it('takes its key by a SHA-256 alone', () => {
    expect(loadConfig({}).friendsKey).toBeNull();
    expect(loadConfig({ FRIENDS_KEY_SHA256: 'AB'.repeat(32) }).friendsKey).toBe('ab'.repeat(32));
    expect(() => loadConfig({ FRIENDS_KEY_SHA256: key })).toThrow(/FRIENDS_KEY_SHA256/);
  });
});
