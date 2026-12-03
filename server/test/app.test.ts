import path from 'node:path';
import request from 'supertest';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { PROTOCOL_VERSION } from '@stargate/shared';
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
    const res = await request(testApp({ config: { webDir: path.join(web.dir, 'missing') } }).app).get('/');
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
