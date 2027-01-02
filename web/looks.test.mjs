import assert from 'node:assert/strict';
import test from 'node:test';
import { namesIn } from './looks.js';

test('the shaders are found in a list of a folder, each once', () => {
  const list = '<li><a href="sky.wesl">sky.wesl</a><li><a href="ground.wesl">ground.wesl</a><a href="mod.rs">';
  assert.deepEqual(namesIn(list), ['ground.wesl', 'sky.wesl']);
  assert.deepEqual(namesIn('nothing'), []);
});
