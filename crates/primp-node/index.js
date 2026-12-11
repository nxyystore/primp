'use strict';

// Hand-written rather than emitted by `napi build --platform`: napi's TypeScript
// emitter cannot declare the module-level `delete()` verb (a reserved word in
// declaration position) and aborts the build before writing the loader. The npm
// scripts therefore pass `--binary-only` and this file owns the resolution order.

const fs = require('fs');
const path = require('path');

const BINARY_NAME = 'primp-node';

/** libc flavour on Linux: 'gnu' on glibc, 'musl' on Alpine-style images. */
function detectLibc() {
  if (process.platform !== 'linux') return null;

  if (process.report && typeof process.report.getReport === 'function') {
    try {
      const header = process.report.getReport().header;
      if (header && header.glibcVersionRuntime) return 'gnu';
    } catch {
      // process.report is best-effort; fall through to the file probe
    }
  }

  for (const candidate of [
    '/lib/ld-musl-x86_64.so.1',
    '/lib/ld-musl-aarch64.so.1',
    '/lib/ld-musl-armhf.so.1',
  ]) {
    if (fs.existsSync(candidate)) return 'musl';
  }
  return 'gnu';
}

/** `win32-x64-msvc`, `linux-arm64-gnu`, `darwin-arm64`, … */
function platformSuffix() {
  const { platform, arch } = process;
  if (platform === 'win32') return `win32-${arch}-msvc`;
  if (platform === 'linux') return `linux-${arch}-${detectLibc()}`;
  return `${platform}-${arch}`;
}

function loadAddon() {
  const suffix = platformSuffix();
  const attempts = [];

  // Local files first: CI artifacts and `npm run build` output.
  for (const file of [
    path.join(__dirname, `${BINARY_NAME}.${suffix}.node`),
    path.join(__dirname, `${BINARY_NAME}.node`),
  ]) {
    if (!fs.existsSync(file)) {
      attempts.push(`${file} (missing)`);
      continue;
    }
    try {
      return require(file);
    } catch (err) {
      attempts.push(`${file} (${err.message})`);
    }
  }

  // Published per-platform packages, resolved through optionalDependencies.
  for (const pkg of [`${BINARY_NAME}-${suffix}`, `@${BINARY_NAME}/${suffix}`]) {
    try {
      return require(pkg);
    } catch (err) {
      attempts.push(`${pkg} (${err.code === 'MODULE_NOT_FOUND' ? 'not installed' : err.message})`);
    }
  }

  const libc = detectLibc();
  throw new Error(
    `primp-node has no native binary for ${process.platform}/${process.arch}` +
      `${libc ? ` (${libc} libc)` : ''}.\n` +
      `Tried:\n  ${attempts.join('\n  ')}\n` +
      'Install the matching platform package, or build from source with `npm run build`.\n' +
      'Optional dependencies are required: `--omit=optional` and `--no-optional` break this module.',
  );
}

// Exported as individual properties rather than one object literal: Node
// discovers a CommonJS module's named ESM exports by static analysis, and a
// single `module.exports = loadAddon()` is opaque to it. Without these lines,
// `import { Client } from 'primp-node'` fails with "Named export not found".
const addon = loadAddon();

module.exports.Client = addon.Client;
module.exports.Response = addon.Response;
module.exports.get = addon.get;
module.exports.head = addon.head;
module.exports.options = addon.options;
module.exports.delete = addon.delete;
module.exports.post = addon.post;
module.exports.put = addon.put;
module.exports.patch = addon.patch;
module.exports.request = addon.request;
