import { defineConfig } from '@playwright/test';
import { address, password, port, profile } from './support/server';

export default defineConfig({
  testDir: 'tests',
  outputDir: 'test-results',
  reporter: [['list'], ['html', { outputFolder: 'report', open: 'never' }]],
  forbidOnly: Boolean(process.env['CI']),
  // One server and one database, so one test at a time.
  workers: 1,
  use: {
    baseURL: address,
    trace: 'retain-on-failure',
    // Nothing moves by itself, so no test depends on how far a movement has come. The test of the
    // opening deck turns the movement on.
    reducedMotion: 'reduce',
    launchOptions: {
      // Nothing the browser does here can reach another site.
      args: ['--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE localhost'],
    },
  },
  projects: [
    { name: 'pc', use: { viewport: { width: 1440, height: 900 } } },
    {
      name: 'phone',
      use: { viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true },
    },
  ],
  webServer: {
    command: './serve.sh',
    env: {
      PORT: String(port),
      HOST: address,
      PASSWORD: password,
      HANDLE: profile.handle,
      TAGLINE: profile.tagline,
    },
    url: address,
    gracefulShutdown: { signal: 'SIGTERM', timeout: 5000 },
  },
});
