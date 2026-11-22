const {test} = require('node:test');
const assert = require('node:assert/strict');
const {readFileSync} = require('node:fs');
const {Script} = require('node:vm');
const {resolve} = require('node:path');
const root = resolve(__dirname, '../..');
test('authored interactive example contains syntactically valid scripts', () => {
  const html = readFileSync(resolve(root, 'examples/interactive/curve.html'), 'utf8');
  const scripts = [...html.matchAll(/<script>([\s\S]*?)<\/script>/g)];
  assert.ok(scripts.length > 0);
  for (const [, source] of scripts) assert.doesNotThrow(() => new Script(source));
});
test('bundled interactive launcher and export viewer scripts parse', () => {
  for (const file of ['assets/interactive/interactive.js', 'assets/export/export.js']) {
    assert.doesNotThrow(() => new Script(readFileSync(resolve(root, file), 'utf8'), {filename: file}));
  }
});
