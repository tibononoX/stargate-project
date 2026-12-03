import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import request from 'supertest';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { PROTOCOL_VERSION } from '@stargate/shared';
import { createApp } from '../src/app.js';
import { loadConfig } from '../src/config.js';

// a fake web build: the page and one hashed asset
let webDir: string;
beforeAll(() => {
  webDir = fs.mkdtempSync(path.join(os.tmpdir(), 'stargate-web-'));
  fs.writeFileSync(path.join(webDir, 'index.html'), '<!doctype html><title>Stargate</title>');
  fs.mkdirSync(path.join(webDir, 'assets'));
  fs.writeFileSync(path.join(webDir, 'assets', 'app-abc123.js'), 'console.log(1)');
});
afterAll(() => fs.rmSync(webDir, { recursive: true, force: true }));

const app = () => createApp({ ...loadConfig({}), webDir });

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
    const res = await request(createApp({ ...loadConfig({}), webDir: path.join(webDir, 'missing') })).get('/');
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
