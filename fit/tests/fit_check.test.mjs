// Runs the five fit helpers in headless Chromium (musicindex ADR 0065, How This Decision
// Is Checked), and the UI checks of musicindex ADR 0148 R-UICHECK-1 item 5: one fault of each
// kind and one page with no fault. Each fault page has one fault. The helper for that fault must give one
// finding, and the other helpers must give none. The two pages control-overflow and
// overlap come from the website at 761 px on 2026-11-13. The correct page must give no finding.
//
// The test sends each helper to the page as source text, as a walk script of an app does.
// It needs Node.js 22 or later and Chromium. Set CHROMIUM to the path of the browser
// when `chromium` is not on the PATH.
//
// Usage: node --test fit/tests/fit_check.test.mjs
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, before, test } from 'node:test';

import {
  ALLOW_BREAK_ATTRIBUTE, axeFindings, axeRun, baselineEntries, baselineFindings, contrastFindings, controlNames, edgeCuts,
  findingKey, fitMessage, isGateFinding, labelFindings, mergeGateRuns, overflows, overlaps, stableElements, termListFaults,
  unnamedControls, unsizedIcons, wordBreaks,
} from '../web/fit-check.mjs';

const AXE_SOURCE = readFileSync(new URL('../vendor/axe-core/axe.min.js', import.meta.url), 'utf8');

const WIDTH = 400;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

const style = `<style>
  * { box-sizing: border-box; }
  body { margin: 0; font: 16px/1.25 sans-serif; }
  .group { margin: 0 16px; padding: 16px; border: 1px solid; }
  .segmented { display: flex; gap: 8px; }
  .segment { display: block; white-space: nowrap; padding: 0 8px; }
</style>`;
const page = (body) => `<!doctype html><html lang="en"><meta charset="utf-8"><title>Fit check</title>${style}<body>${body}</body></html>`;

const pages = {
  correct: page(`
    <div class="group">
      <p>A row of short words that wraps at the spaces between the words in the group.</p>
      <label>Name <input style="width: 150px"></label>
      <details><summary>More</summary><p>The text of a closed disclosure</p></details>
    </div>
    <p ${ALLOW_BREAK_ATTRIBUTE} style="overflow-wrap: anywhere">https://example.com/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa</p>
    <div style="overflow-x: auto"><table style="width: 900px"><tr><td>A wide table in a scroll area</td></tr></table></div>
    <p>A self-titled release</p>
    <div class="segmented" role="radiogroup" aria-label="Kind">
      <span class="segment" role="radio" aria-checked="true">Releases 20+</span><span class="segment" role="radio" aria-checked="false">Tracks</span>
    </div>
    <p><button>Back</button> <button disabled style="opacity: 0.4">Forward</button> <input placeholder="Search"></p>
    <dialog id="layer"><button>Close</button></dialog>`),
  'control-overflow': page(`
    <div class="segmented" role="radiogroup">
      <span class="segment" role="radio" style="width: 60px">Releases 20+</span><span class="segment" role="radio">Tracks</span>
    </div>`),
  overlap: page(`
    <div style="position: relative; height: 48px">
      <input placeholder="Search" style="position: absolute; left: 0; width: 200px">
      <button disabled style="position: absolute; left: 150px; opacity: 0.4">Forward</button>
    </div>`),
  'edge-cut': page(`
    <div class="group">
      <p>Text with inner space</p>
      <p style="margin-left: -24px">Cut text</p>
    </div>`),
  overflow: page(`
    <p>Text in the window</p>
    <div style="width: 600px"><span>A box that is wider than the window</span></div>`),
  'word-break': page(`
    <p>Text in the window</p>
    <p style="width: 40px; overflow-wrap: anywhere">Releases</p>`),
  // Studio finding 9 of the rc.27 human check: an icon with no size (R-FIT-7).
  'unsized-icon': page(`
    <p>Value routes <svg class="icon" viewBox="0 0 24 24"></svg></p>`),
};

let chrome;
let profile;
let ws;
let id = 0;
const pending = new Map();
const waiters = [];

const send = (method, params = {}) => new Promise((resolve, reject) => {
  const n = ++id;
  pending.set(n, (msg) => (msg.error ? reject(new Error(`${method}: ${msg.error.message}`)) : resolve(msg.result)));
  ws.send(JSON.stringify({ id: n, method, params }));
});
const event = (method) => new Promise((resolve) => waiters.push({ method, resolve }));

const evaluate = async (expression) => {
  const r = await send('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true });
  if (r.exceptionDetails) throw new Error(`${expression.slice(0, 60)} -> ${JSON.stringify(r.exceptionDetails)}`);
  return r.result.value;
};

const open = async (html) => {
  const loaded = event('Page.loadEventFired');
  await send('Page.navigate', { url: `data:text/html;charset=utf-8,${encodeURIComponent(html)}` });
  await loaded;
};

const run = async () => ({
  'edge-cut': await evaluate(`(${edgeCuts})()`),
  overflow: await evaluate(`(${overflows})()`),
  overlap: await evaluate(`(${overlaps})()`),
  'word-break': await evaluate(`(${wordBreaks})()`),
  'unsized-icon': await evaluate(`(${unsizedIcons})()`),
});
const none = { 'edge-cut': [], overflow: [], overlap: [], 'word-break': [], 'unsized-icon': [] };

before(async () => {
  profile = mkdtempSync(join(tmpdir(), 'fit-check-'));
  chrome = spawn(process.env.CHROMIUM || 'chromium', [
    '--headless=new', '--no-sandbox', '--disable-gpu', '--disable-crash-reporter', '--disable-breakpad',
    '--remote-debugging-port=0', `--user-data-dir=${profile}`, 'about:blank',
  ], { stdio: 'ignore', env: { ...process.env, HOME: profile, XDG_CONFIG_HOME: profile, XDG_CACHE_HOME: profile } });
  let port;
  for (let i = 0; i < 100 && !port; i++) {
    await sleep(100);
    try { port = readFileSync(join(profile, 'DevToolsActivePort'), 'utf8').split('\n')[0]; } catch (_) {}
  }
  assert.ok(port, 'Chromium did not start. Install Chromium, or set CHROMIUM to its path.');
  const target = await (await fetch(`http://127.0.0.1:${port}/json/new?about:blank`, { method: 'PUT' })).json();
  ws = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((r) => ws.addEventListener('open', r));
  ws.addEventListener('message', (m) => {
    const msg = JSON.parse(m.data);
    if (msg.id && pending.has(msg.id)) { pending.get(msg.id)(msg); pending.delete(msg.id); }
    for (let i = waiters.length - 1; i >= 0; i--) {
      if (waiters[i].method === msg.method) { waiters[i].resolve(msg.params); waiters.splice(i, 1); }
    }
  });
  await send('Page.enable');
  await send('Emulation.setDeviceMetricsOverride', { width: WIDTH, height: 800, deviceScaleFactor: 1, mobile: false });
});

after(async () => {
  ws?.close();
  if (chrome && chrome.exitCode === null) {
    const exited = new Promise((r) => chrome.once('exit', r));
    chrome.kill();
    await exited;
  }
  if (profile) rmSync(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 100 });
});

// musicindex ADR 0065 R-FIT-7 item 4: the method to confirm. In Chromium,
// computedStyleMap() gives the keyword `auto` for the width and the height of an svg
// element when no attribute and no CSS rule sets them.
test('R-FIT-7 item 4: computedStyleMap gives auto only for an svg size with no author value', async () => {
  await open(page(`
    <style>
      .sized { width: 20px; height: 20px; }
      .defaulted :where(svg:not([width])) { width: 1em; }
      .defaulted :where(svg:not([height])) { height: 1em; }
    </style>
    <svg id="none" viewBox="0 0 24 24"></svg>
    <svg id="attributes" width="16" height="16" viewBox="0 0 24 24"></svg>
    <svg id="only-width" width="16" viewBox="0 0 24 24"></svg>
    <svg id="css" class="sized" viewBox="0 0 24 24"></svg>
    <div class="defaulted"><svg id="default-rule" viewBox="0 0 24 24"></svg></div>`));
  const sizes = await evaluate(`Object.fromEntries([...document.querySelectorAll('svg')].map((e) => {
    const m = e.computedStyleMap();
    return [e.id, [String(m.get('width')), String(m.get('height'))]];
  }))`);
  assert.deepEqual(sizes, {
    none: ['auto', 'auto'],
    attributes: ['16px', '16px'],
    'only-width': ['16px', 'auto'],
    css: ['20px', '20px'],
    'default-rule': ['16px', '16px'],
  });
});

test('the correct page gives no finding', async () => {
  await open(pages.correct);
  assert.deepEqual(await run(), none);
});

for (const [name, fault] of [
  ['edge-cut', 'edge-cut'], ['overflow', 'overflow'], ['control-overflow', 'overflow'], ['overlap', 'overlap'], ['word-break', 'word-break'],
  ['unsized-icon', 'unsized-icon'],
]) {
  test(`the ${name} page gives one ${fault} finding and no other finding`, async () => {
    await open(pages[name]);
    const found = await run();
    for (const [helper, list] of Object.entries(found)) {
      assert.equal(list.length, helper === fault ? 1 : 0, `${helper} on the ${name} page: ${JSON.stringify(list)}`);
    }
    assert.equal(found[fault][0].fault, fault);
  });
}

test('a control overflow finding names the control', async () => {
  await open(pages['control-overflow']);
  const [finding] = await evaluate(`(${overflows})()`);
  assert.equal(finding.box, 'control');
  assert.equal(finding.text, 'Releases 20+');
});

const clipFindings = (options = {}) => evaluate(`(${overflows})(${JSON.stringify(options)})`);
const clipBox = (content, css = '', attributes = 'class="panel"') =>
  `<div ${attributes} style="width: 100px; overflow: hidden; ${css}">${content}</div>`;
const wideText = '<span style="white-space: nowrap">A long text that extends past the right edge</span>';
const studioHead = (fixed) => page(`
  <style>
    .page-head { display: grid; grid-template-columns: auto ${fixed ? 'minmax(0, 1fr)' : '1fr'}; overflow: hidden; }
    .artwork { width: 160px; }
    .page-head h1, .page-head p { white-space: ${fixed ? 'normal' : 'nowrap'}; }
    .address { overflow-wrap: ${fixed ? 'anywhere' : 'normal'}; }
    .page-head button { display: block; margin-left: auto; }
  </style>
  <header class="page-head">
    <div class="artwork"></div>
    <div>
      <h1>The complete collection of recordings from the winter concert series</h1>
      <p class="address" ${ALLOW_BREAK_ATTRIBUTE}>
        https://example.com/audio/catalog/concerts/recordings/winter/concert/series/complete/audio/archive
      </p>
      <p>Use this address to find the recordings from the winter concert series
        before you save them to your library.</p>
      <button>Copy address</button>
    </div>
  </header>`);

test('the Studio page head gives one clip finding at 761 px', async () => {
  await send('Emulation.setDeviceMetricsOverride', { width: 761, height: 800, deviceScaleFactor: 1, mobile: false });
  try {
    await open(studioHead(false));
    const found = await run();
    assert.deepEqual({ ...found, overflow: [] }, none);
    assert.equal(found.overflow.length, 1);
    const [finding] = found.overflow;
    assert.equal(finding.fault, 'overflow');
    assert.equal(finding.box, 'clip');
    assert.equal(finding.text, 'The complete collection of recordings from the winter concer');
    assert.match(finding.detail, /^\d+ px at header\.page-head and 3 more$/);
    const message = fitMessage(finding, 761);
    assert.match(message, /^musicindex ADR 0065 R-FIT-3: at 761 px .*\d+ px at header\.page-head/);
    assert.match(message, /minmax\(0, 1fr\).*min-width: 0.*wrap.*ellipsis/);

    await open(studioHead(true));
    assert.deepEqual(await run(), none);
  } finally {
    await send('Emulation.setDeviceMetricsOverride', {
      width: WIDTH, height: 800, deviceScaleFactor: 1, mobile: false,
    });
  }
});

for (const [name, html, box] of [
  ['a button', clipBox('<button style="width: 180px">Copy</button>', '', 'id="panel"'), 'div#panel'],
  ['a custom control', clipBox('<div role="switch" aria-label="Play" style="width: 180px; height: 20px"></div>'),
    'div.panel'],
  ['text and overflow-x clip', clipBox(wideText, 'overflow: visible; overflow-x: clip'), 'div.panel'],
  ['text in a flex box', clipBox(wideText, 'display: flex; text-overflow: ellipsis'), 'div.panel'],
  ['an ellipsis box', clipBox(clipBox(wideText, 'width: 180px; text-overflow: ellipsis')), 'div.panel'],
  ['nested boxes at the same edge', clipBox(clipBox(wideText, '', 'class="inner"')), 'div.inner'],
  ['text past the padding edge', clipBox('<button style="width: 90px">Copy</button>', 'border-right: 20px solid'),
    'div.panel'],
  ['an absolute button with a containing block', clipBox(
    '<button style="position: absolute; width: 180px">Copy</button>', 'position:relative; height:40px',
  ), 'div.panel'],
  ['a fixed button with a transform on its containing block', clipBox(
    '<button style="position: fixed; width: 180px">Copy</button>', 'transform:translateX(0); height:40px',
  ), 'div.panel'],
]) {
  test(`the clip check finds ${name}`, async () => {
    await open(page(html));
    const found = await clipFindings({ controls: '[role=switch]' });
    assert.equal(found.length, 1, JSON.stringify(found));
    assert.equal(found[0].box, 'clip');
    assert.ok(found[0].detail.endsWith(`at ${box}`), found[0].detail);
  });
}

for (const [name, html] of [
  ['an ellipsis', clipBox('A long line of text with an ellipsis', 'text-overflow:ellipsis; white-space:nowrap')],
  ['an ellipsis with an inline child', clipBox(wideText, 'text-overflow: ellipsis')],
  ['an ellipsis with a display contents child', clipBox(
    `<span style="display: contents">${wideText}</span>`, 'text-overflow: ellipsis',
  )],
  ['a line clamp', clipBox(wideText, 'display:-webkit-box; -webkit-box-orient:vertical; -webkit-line-clamp:1')],
  ['visually hidden text', clipBox(`<span style="position:absolute; width:1px; height:1px; clip:rect(0,0,0,0)">
    ${wideText}</span>`, 'position:relative; height:20px')],
  ['hidden visibility', clipBox(`<span style="visibility:hidden">${wideText}</span>`)],
  ['zero opacity', clipBox(`<span style="opacity:0">${wideText}</span>`)],
  ['a scroll area in a box that clips', clipBox(`<div style="overflow-x:auto">${wideText}</div>`)],
  ['a clip box below a scroll area', `<div style="height:20px; overflow:auto">
    <div style="height:30px"></div>${clipBox(wideText)}</div>`],
  ['a closed box', clipBox(wideText, 'width:0')],
  ['a cut of 1 px', clipBox('<button style="width:101px">Copy</button>')],
  ['content below a clip box', clipBox(`<div style="margin-top: 20px">${wideText}</div>`, 'height:10px')],
  ['an absolute button below its containing block', clipBox(
    '<button style="position:absolute; width:180px">Copy</button>', 'height:40px',
  )],
  ['a fixed button below a positioned ancestor', clipBox(
    '<button style="position:fixed; width:180px">Copy</button>', 'position:relative; height:40px',
  )],
  ['an image', clipBox('<img alt="" width="180" height="20">')],
  ['an element that matches allowCut', clipBox(`<span data-allow-cut>${wideText}</span>`)],
]) {
  test(`the clip check skips ${name}`, async () => {
    await open(page(html));
    assert.deepEqual(await clipFindings({ allowCut: '[data-allow-cut]' }), []);
  });
}

test('the clip check keeps a window finding for the same content', async () => {
  await open(page(clipBox('<button style="width: 600px">Copy</button>', 'width:500px')));
  const found = await clipFindings();
  assert.equal(found.length, 1, JSON.stringify(found));
  assert.equal(found[0].box, 'window');
});

test('a clear button in the padding of a field is not an overlap', async () => {
  await open(page(`
    <div style="position: relative; width: 200px">
      <input id="q" placeholder="Search" style="width: 200px; padding-right: 44px">
      <button style="position: absolute; right: 0; top: 0; width: 32px">X</button>
    </div>`));
  assert.deepEqual(await run(), none);
});

// The case of Studio Settings at 761 px on 2026-11-14: a row below the end of the
// scroll area of the side panel is not visible, and it is not an overlap.
const scrollPage = (top) => page(`
  <div style="position: relative">
    <div style="height: 100px; overflow-y: auto">
      <div style="height: ${top}px"></div>
      <button style="display: block; height: 30px">In the scroll area</button>
      <div style="height: 200px"></div>
    </div>
    <button style="position: absolute; left: 0; top: ${top}px; height: 30px">Below</button>
  </div>`);

test('a control below the end of a scroll area is not an overlap', async () => {
  await open(scrollPage(150));
  assert.deepEqual(await run(), none);
});

test('a visible control in a scroll area is still an overlap', async () => {
  await open(scrollPage(20));
  const found = await evaluate(`(${overlaps})()`);
  assert.equal(found.length, 1, JSON.stringify(found));
});

test('an open dialog is a layer over the controls under it', async () => {
  await open(pages.overlap.replace('</body>', '<dialog id="layer"><button>Close</button></dialog></body>'));
  await evaluate(`document.getElementById('layer').showModal()`);
  assert.deepEqual(await evaluate(`(${overlaps})()`), []);
});

// Studio finding 118 on 2026-11-23: a walk scrolls the page, and a page control moves
// below a sticky toolbar. The pair is not an overlap. Two controls that overlap in
// one toolbar are an overlap.
const toolbarPage = (forward) => page(`
  <header style="position: sticky; top: 0; height: 48px; background: white">
    <button style="position: absolute; left: 0; top: 8px; width: 120px">Back</button>
    ${forward ? '<button style="position: absolute; left: 80px; top: 8px; width: 120px">Forward</button>' : ''}
  </header>
  <div style="height: 300px"></div>
  <button id="artwork" style="display: block; width: 200px; height: 40px">Artwork</button>
  <div style="height: 2000px"></div>`);

test('a page control that scrolls below a sticky toolbar is not an overlap', async () => {
  await open(toolbarPage(false));
  await evaluate(`window.scrollTo(0, document.getElementById('artwork').offsetTop - 10)`);
  const r = await evaluate(`document.getElementById('artwork').getBoundingClientRect().top`);
  assert.ok(r < 40, `the Artwork button must be below the toolbar, top ${r} px`);
  assert.deepEqual(await evaluate(`(${overlaps})()`), []);
});

test('two controls that overlap in one sticky toolbar are an overlap', async () => {
  await open(toolbarPage(true));
  await evaluate(`window.scrollTo(0, document.getElementById('artwork').offsetTop - 10)`);
  const found = await evaluate(`(${overlaps})()`);
  assert.equal(found.length, 1, JSON.stringify(found));
  assert.equal(found[0].text, '"Back" and "Forward"');
});

test('the opt-out attribute removes a break inside a word', async () => {
  await open(page(`<p style="width: 40px; overflow-wrap: anywhere">Releases</p>
    <p ${ALLOW_BREAK_ATTRIBUTE}><span style="display: block; width: 40px; overflow-wrap: anywhere">Releases</span></p>`));
  const found = await evaluate(`(${wordBreaks})()`);
  assert.equal(found.length, 1, JSON.stringify(found));
});

test('the failure message names the record, the width and the fix', () => {
  const message = fitMessage({ fault: 'word-break', text: 'Releases', detail: 'Releases' }, 761);
  assert.match(message, /^musicindex ADR 0065 R-FIT-3: at 761 px the text "Releases" breaks inside a word/);
  assert.match(message, /musicindex ADR 0080 R-FIT-1 item 2/);
  assert.match(message, new RegExp(ALLOW_BREAK_ATTRIBUTE));
  assert.match(fitMessage({ fault: 'overflow', box: 'control', text: 'Releases 20+', detail: 'content 94 px in a box of 82 px' }, 761),
    /^musicindex ADR 0065 R-FIT-3: at 761 px the content of the control "Releases 20\+" is wider than the control/);
  for (const fault of ['edge-cut', 'overflow', 'overlap']) {
    assert.match(fitMessage({ fault, text: 'x', detail: '3 px' }, 390), /^musicindex ADR 0065 R-FIT-3: at 390 px .*\n\S/);
  }
});

// R-FIT-7 items 1 and 2: each svg element of this page has an author size, or is not in the rule.
test('an svg element with an author size, in an other svg element or not visible is not unsized', async () => {
  await open(page(`
    <style>
      :where(svg:not([width])) { width: 1em; }
      :where(svg:not([height])) { height: 1em; }
      .sized { width: 20px; height: 20px; }
      .outer { width: 40px; height: 40px; }
    </style>
    <p>Attributes <svg width="16" height="16" viewBox="0 0 24 24"></svg></p>
    <p>A CSS rule <svg class="sized" viewBox="0 0 24 24"></svg></p>
    <p>The default rule <svg class="icon" viewBox="0 0 24 24"></svg></p>
    <p>Nested <svg class="outer" viewBox="0 0 24 24"><svg viewBox="0 0 24 24"></svg></svg></p>`));
  assert.deepEqual(await evaluate(`(${unsizedIcons})()`), []);
  await open(page(`<div style="display: none"><svg class="icon" viewBox="0 0 24 24"></svg></div>`));
  assert.deepEqual(await evaluate(`(${unsizedIcons})()`), []);
});

test('an svg element with only a width attribute is unsized', async () => {
  await open(page(`<p>Width only <svg width="16" viewBox="0 0 24 24"></svg></p>`));
  const found = await evaluate(`(${unsizedIcons})()`);
  assert.deepEqual(found, [{ fault: 'unsized-icon', text: 'svg', detail: 'Width only' }]);
});

test('the R-FIT-7 failure message names the record, the svg and the fix', async () => {
  await open(pages['unsized-icon']);
  const [finding] = await evaluate(`(${unsizedIcons})()`);
  assert.deepEqual(finding, { fault: 'unsized-icon', text: 'icon', detail: 'Value routes' });
  assert.equal(fitMessage(finding, 761),
    'musicindex ADR 0065 R-FIT-7: at 761 px the svg "icon" in "Value routes" has no width or height.\n'
    + 'Give it a size in CSS or with the width and height attributes.');
});

// musicindex ADR 0148 R-UICHECK-1 to R-UICHECK-3. The walk script makes each protocol call, and the
// checks read the results. These tests make the same calls.
const axTree = () => send('Accessibility.getFullAXTree');
const axe = async () => {
  await evaluate(AXE_SOURCE);
  return evaluate(`(${axeRun})()`);
};
const faults = (list) => list.filter((finding) => !finding.report);

test('R-UICHECK-1: the correct page gives no UI check fault', async () => {
  await open(pages.correct);
  assert.deepEqual(unnamedControls(await axTree()), []);
  const results = await axe();
  assert.deepEqual(contrastFindings(results), []);
  assert.deepEqual(faults(axeFindings(results)), []);
});

test('R-UICHECK-1: a button with only an icon and an empty link are controls with no name', async () => {
  await open(page(`
    <nav aria-label="Toolbar"><button><svg width="16" height="16"></svg></button></nav>
    <p><a href="#top"></a> <button>Back</button></p>
    <div aria-hidden="true"><button></button></div>`));
  assert.deepEqual(unnamedControls(await axTree()), [
    { fault: 'unnamed-control', text: 'button', detail: 'Toolbar' },
    { fault: 'unnamed-control', text: 'link', detail: '' },
  ]);
});

test('R-UICHECK-1: a pale text is a contrast fault, and the axe findings do not give it again', async () => {
  await open(page(`<p style="color: #bbb; background: #fff">Pale text</p><p>Dark text</p>`));
  const results = await axe();
  assert.deepEqual(contrastFindings(results), [{ fault: 'low-contrast', text: 'p:nth-child(1)', detail: '1.91:1, and AA needs 4.5:1' }]);
  assert.deepEqual(axeFindings(results).filter((finding) => finding.rule === 'color-contrast'), []);
});

test('R-UICHECK-3: an image with no text alternative is an axe fault', async () => {
  await open(page(`<p><img src="data:image/gif;base64,R0lGODlhAQABAAAAACw=" width="10" height="10"></p>`));
  const found = faults(axeFindings(await axe()));
  assert.deepEqual(found.map((finding) => [finding.rule, finding.impact, finding.text]), [['image-alt', 'critical', 'img']]);
  assert.match(found[0].helpUrl, /^https:\/\/dequeuniversity\.com\/rules\/axe\/4\.14\/image-alt/);
});

test('R-UICHECK-3: critical and serious are faults, and each other impact is a report line', () => {
  const results = { violations: [
    { id: 'image-alt', impact: 'critical', help: 'Images must have alternative text', helpUrl: 'u1', nodes: [{ target: ['img'], impact: 'critical' }] },
    { id: 'list', impact: 'serious', help: 'Lists', helpUrl: 'u2', nodes: [{ target: [['my-app', 'ul']], impact: 'serious' }] },
    { id: 'region', impact: 'moderate', help: 'Landmarks', helpUrl: 'u3', nodes: [{ target: ['p'], impact: 'moderate' }] },
    { id: 'heading-order', impact: 'minor', help: 'Headings', helpUrl: 'u4', nodes: [{ target: ['h3'] }] },
  ] };
  assert.deepEqual(axeFindings(results).map((finding) => [finding.rule, finding.text, finding.report ?? false]), [
    ['image-alt', 'img', false], ['list', 'my-app ul', false], ['region', 'p', true], ['heading-order', 'h3', true],
  ]);
});

const terms = { terms: [
  { job: 'Open the search of the catalog', label: 'Search', forbidden: ['Find', 'Look up'] },
  { job: 'Close a sheet', label: 'Close', forbidden: ['Cancel', 'Dismiss'] },
] };

test('R-UICHECK-2: a correct term list has no fault', () => {
  assert.deepEqual(termListFaults(terms), []);
});

test('R-UICHECK-2: two entries that give one label to two jobs are a fault', () => {
  const list = { terms: [...terms.terms, { job: 'Close the window', label: ' close ', forbidden: [] }] };
  assert.deepEqual(termListFaults(list), [
    { fault: 'label-two-jobs', text: 'Close', detail: '"Close a sheet" and "Close the window"' },
  ]);
});

test('R-UICHECK-2: an entry with an incorrect form is a fault', () => {
  assert.deepEqual(termListFaults({ terms: [{ job: 'Play', label: '', forbidden: 'Start' }] }), [
    { fault: 'term-list-format', text: '1', detail: 'no label, "forbidden" is not a list of words' },
  ]);
  assert.deepEqual(termListFaults([]), [{ fault: 'term-list-format', text: 'terms', detail: 'the list has no array "terms"' }]);
});

test('R-UICHECK-2: a forbidden control name is a fault, and an unlisted name is a report line', async () => {
  await open(page(`
    <p><button>Search</button> <button>Find</button> <a href="#more">More releases</a></p>
    <div role="tablist"><span role="tab" aria-selected="true">Close</span></div>
    <p><button aria-hidden="true">Dismiss</button> <button>search</button></p>`));
  const names = controlNames(await axTree());
  assert.deepEqual(names, ['Search', 'Find', 'More releases', 'Close', 'search']);
  assert.deepEqual(labelFindings(terms, names), [
    { fault: 'forbidden-label', text: 'Find', detail: 'Open the search of the catalog', label: 'Search' },
    { fault: 'unlisted-label', text: 'More releases', detail: '', report: true },
  ]);
  assert.deepEqual(labelFindings(terms, ['Search', 'Close']), []);
});

test('R-UICHECK-1 item 3: each UI check message names the record, the rule, the page, the width and the fix', () => {
  const messages = [
    [{ fault: 'unnamed-control', text: 'button', detail: 'Toolbar' }, /^musicindex ADR 0148 R-UICHECK-1: on search\.html at 761 px a button control has no name \(in "Toolbar"\)\.\nGive/],
    [{ fault: 'low-contrast', text: 'p', detail: '1.92:1, and AA needs 4.5:1' }, /^musicindex ADR 0148 R-UICHECK-1: on search\.html at 761 px the text of p has the contrast 1\.92:1, and AA needs 4\.5:1 \(WCAG AA\)\.\nMake/],
    [{ fault: 'forbidden-label', text: 'Find', detail: 'Open the search', label: 'Search' }, /^musicindex ADR 0148 R-UICHECK-2: on search\.html at 761 px the control "Find" .*\nUse the label "Search"/],
    [{ fault: 'unlisted-label', text: 'More', detail: '', report: true }, /^musicindex ADR 0148 R-UICHECK-2 item 5: on search\.html at 761 px .* This is a report line\.\nAdd/],
    [{ fault: 'axe', text: 'img', detail: 'Images must have alternative text', rule: 'image-alt', impact: 'critical', helpUrl: 'https://x' }, /^musicindex ADR 0148 R-UICHECK-3: on search\.html at 761 px the axe-core rule "image-alt" \(critical\) finds img: Images must have alternative text\.\nCorrect the element\. .*https:\/\/x$/],
  ];
  for (const [finding, pattern] of messages) assert.match(fitMessage(finding, 761, 'search.html'), pattern);
  assert.match(fitMessage({ fault: 'label-two-jobs', text: 'Close', detail: '"a" and "b"' }, 761),
    /^musicindex ADR 0148 R-UICHECK-2: the term list gives the label "Close" to more than one job: "a" and "b"\.\nGive each job its own label\.$/);
});

// A visually hidden text, as the `.visually-hidden` class of Studio and the website gives it.
const hiddenStyle = 'position: absolute; top: 0; width: 1px; height: 1px; padding: 0; margin: -1px; overflow: hidden; white-space: nowrap; border: 0';

test('a visually hidden text or field at the edge of its group is not an edge cut or an overflow', async () => {
  await open(page(`<div class="group" style="position: relative">
      <span style="${hiddenStyle}; left: 0; clip-path: inset(50%)">Hidden heading of the group</span>
      <span style="${hiddenStyle}; left: 0; clip: rect(0 0 0 0)">Older hidden text</span>
      <span style="${hiddenStyle}; left: 0"><b>Hidden text in a child</b></span>
      <input aria-label="Hidden field" style="${hiddenStyle}; left: 0">
      <p>Visible text</p>
    </div>`));
  assert.deepEqual(await run(), none);
});

// When the hidden text makes the page scroll to the side, the finding "the page" stays.
test('a visually hidden text past the window edge is not an overflow', async () => {
  await open(page(`<div style="position: relative"><span style="${hiddenStyle}; left: 500px">Hidden text past the window edge</span></div>`));
  const found = await run();
  assert.deepEqual(found.overflow.filter((finding) => finding.text.startsWith('<span')), []);
});

test('a visible text at the edge of its group is still an edge cut', async () => {
  await open(page(`<div class="group" style="position: relative">
      <span style="position: absolute; top: 0; left: 0">Visible text at the edge</span><p>Visible text</p>
    </div>`));
  const found = await run();
  assert.deepEqual(found['edge-cut'].map((finding) => finding.text), ['Visible text at the edge']);
});

test('R-UICHECK-4 item 5: a disabled control with a pale text is not a contrast finding', async () => {
  await open(page(`
    <p><button disabled style="color: #bbb; background: #fff">Disabled</button></p>
    <p><button aria-disabled="true" style="color: #bbb; background: #fff">Marked disabled</button></p>
    <p><input disabled aria-label="Disabled field" value="Disabled value" style="color: #bbb; background: #fff"></p>
    <p><button style="color: #bbb; background: #fff">Enabled</button></p>`));
  assert.deepEqual(contrastFindings(await axe()).map((finding) => finding.text), ['p:nth-child(4) > button']);
});

const walk = [
  { fault: 'axe', text: 'img', detail: 'Images must have alternative text', rule: 'image-alt', impact: 'critical', helpUrl: 'u' },
  { fault: 'axe', text: 'ul', detail: 'Lists', rule: 'list', impact: 'moderate', helpUrl: 'u', report: true },
  { fault: 'low-contrast', text: 'p.note', detail: '1.91:1, and AA needs 4.5:1' },
  { fault: 'unnamed-control', text: 'button', detail: 'Toolbar' },
  { fault: 'unnamed-control', text: 'button', detail: 'Toolbar' },
  { fault: 'unlisted-label', text: 'More', detail: '', report: true },
  { fault: 'edge-cut', text: 'Title', detail: '0 px from the left edge, 20 px from the right edge' },
];

test('R-UICHECK-4 item 4: the key of a finding is its check, its rule and its element, with no width', () => {
  assert.deepEqual(walk.map(findingKey), [
    { check: 'axe', rule: 'image-alt', element: 'img' },
    { check: 'axe', rule: 'list', element: 'ul' },
    { check: 'low-contrast', rule: 'color-contrast', element: 'p.note' },
    { check: 'unnamed-control', rule: 'button', element: 'Toolbar' },
    { check: 'unnamed-control', rule: 'button', element: 'Toolbar' },
    { check: 'unlisted-label', rule: '', element: 'More' },
    { check: 'edge-cut', rule: '', element: 'Title' },
  ]);
  assert.deepEqual(walk.map(isGateFinding), [true, false, true, true, true, false, false]);
});

test('R-UICHECK-4 item 4: the first baseline list has each gate key one time', () => {
  assert.deepEqual(baselineEntries(walk, 'Cause'), { findings: [
    { check: 'axe', rule: 'image-alt', element: 'img', cause: 'Cause' },
    { check: 'low-contrast', rule: 'color-contrast', element: 'p.note', cause: 'Cause' },
    { check: 'unnamed-control', rule: 'button', element: 'Toolbar', cause: 'Cause' },
  ] });
});

test('R-UICHECK-4 items 5 and 7: only a new gate finding is a fault, and a gone entry is a report line', () => {
  const baseline = { findings: [
    { check: 'axe', rule: 'image-alt', element: 'img', cause: 'The cover has no alt text. Task 3 adds it.' },
    { check: 'unnamed-control', rule: 'button', element: 'Toolbar', cause: 'The icon buttons of the toolbar. Task 4.' },
    { check: 'axe', rule: 'list', element: 'ul', cause: 'A moderate rule needs no entry.' },
    { check: 'axe', rule: 'label', element: 'input', cause: 'Fixed in this commit.' },
  ] };
  const found = baselineFindings(walk, baseline);
  assert.deepEqual(found, [
    walk[2],
    { fault: 'baseline-gone', text: 'ul', detail: 'axe list', check: 'axe', rule: 'list', report: true },
    { fault: 'baseline-gone', text: 'input', detail: 'axe label', check: 'axe', rule: 'label', report: true },
  ]);
  assert.deepEqual(baselineFindings(walk, baselineEntries(walk, 'Cause')), []);
  assert.deepEqual(baselineFindings([], { findings: [] }), []);
});

test('R-UICHECK-4 item 7: an entry with no cause, an incorrect form or a second time is a fault', () => {
  const baseline = { findings: [
    { check: 'axe', rule: 'image-alt', element: 'img', cause: 'Cause' },
    { check: 'axe', rule: 'image-alt', element: 'img', cause: 'Cause again' },
    { check: 'low-contrast', rule: 'color-contrast', element: 'p.note' },
    { check: 'unnamed-control', element: 'Toolbar', cause: '  ' },
    { rule: 'image-alt', cause: 'Cause' },
  ] };
  assert.deepEqual(baselineFindings(walk, baseline).filter((finding) => finding.fault === 'baseline-format'), [
    { fault: 'baseline-format', text: '2', detail: 'the same key as entry 1' },
    { fault: 'baseline-format', text: '3', detail: 'no cause' },
    { fault: 'baseline-format', text: '4', detail: 'no rule, no cause' },
    { fault: 'baseline-format', text: '5', detail: 'no check, no element' },
  ]);
  assert.deepEqual(baselineFindings([], {}), [{ fault: 'baseline-format', text: 'findings', detail: 'the list has no array "findings"' }]);
});

test('R-UICHECK-4: each baseline message names the record and the fix', () => {
  assert.match(fitMessage({ fault: 'baseline-gone', text: 'ul', detail: 'axe list', report: true }, 761),
    /^musicindex ADR 0148 R-UICHECK-4 item 7: the walk did not find the baseline entry "axe list" for ul\. This is a report line\.\nRemove the entry/);
  assert.match(fitMessage({ fault: 'baseline-format', text: '3', detail: 'no cause' }, 761),
    /^musicindex ADR 0148 R-UICHECK-4: the baseline entry 3 is not correct: no cause\.\nGive each entry a check, a rule, an element and a cause/);
});

// The axe selector of one of many equal tiles holds the data of the tile, as on the live API.
test('R-UICHECK-4 item 4: the stable element of an axe selector with page data does not change with the data', async () => {
  const tile = ([date, title]) => `<button class="recent-feed-tile" data-feed-title="${title}"><span class="recent-feed-copy">
      <span class="recent-feed-meta" title="${date}" style="color: #bbb; background: #fff">${date}</span></span></button>`;
  const days = [
    [['Jun 21, 2025', 'Motive to Kill'], ['Jun 20, 2025', 'First Light']],
    [['Jun 22, 2025', 'Other Title'], ['Jun 21, 2025', 'Motive to Kill']],
  ];
  const selectors = [];
  const keys = [];
  for (const tiles of days) {
    await open(page(`<main><section class="recent">${tiles.map(tile).join('')}</section></main>`));
    const found = contrastFindings(await axe());
    assert.equal(found.length, 2);
    const elements = await evaluate(`(${stableElements})(${JSON.stringify(found.map((finding) => finding.text))})`);
    selectors.push(...found.map((finding) => finding.text));
    keys.push(...found.map((finding, i) => JSON.stringify(findingKey({ ...finding, element: elements[i] }))));
  }
  assert.ok(selectors.some((selector) => /Jun 2|Motive|First|Other/.test(selector)), `axe gave ${selectors.join(', ')}`);
  assert.deepEqual(new Set(keys), new Set([JSON.stringify({
    check: 'low-contrast', rule: 'color-contrast', element: 'button.recent-feed-tile > span.recent-feed-copy > span.recent-feed-meta',
  })]));
});

test('R-UICHECK-4 item 4: stableElements stops at an id, and keeps a selector with no element', async () => {
  await open(page(`<nav id="toolbar"><div><span class="a b"><i class="icon"></i></span></div></nav>`));
  assert.deepEqual(await evaluate(`(${stableElements})([['#toolbar i.icon'], 'p.none', 'a[[bad'])`), ['#toolbar > span.a.b > i.icon', 'p.none', 'a[[bad']);
  assert.deepEqual(findingKey({ fault: 'axe', rule: 'list', text: 'ul[title="x"]', element: 'ul.rows' }), { check: 'axe', rule: 'list', element: 'ul.rows' });
});

test('R-UICHECK-4 item 7: the merge of two walk cases gives one true list of gone entries', () => {
  const pageCase = [walk[0], walk[1], walk[6]];
  const sheetCase = [walk[2], walk[3], walk[3]];
  const baseline = { findings: [
    { check: 'axe', rule: 'image-alt', element: 'img', cause: 'Seen by the page case.' },
    { check: 'low-contrast', rule: 'color-contrast', element: 'p.note', cause: 'Seen by the sheet case.' },
    { check: 'unnamed-control', rule: 'button', element: 'Toolbar', cause: 'Seen by the sheet case.' },
    { check: 'axe', rule: 'label', element: 'input', cause: 'Seen by no case.' },
  ] };
  const gone = (list) => list.filter((finding) => finding.fault === 'baseline-gone').map((finding) => finding.text);
  // Each case alone gives gone lines for the entries of the other case.
  assert.deepEqual(gone(baselineFindings(pageCase, baseline)), ['p.note', 'Toolbar', 'input']);
  assert.deepEqual(gone(baselineFindings(sheetCase, baseline)), ['img', 'input']);
  // The merge gives only the entry that no case found, from findings or from the entries files.
  const expected = [{ fault: 'baseline-gone', text: 'input', detail: 'axe label', check: 'axe', rule: 'label', report: true }];
  assert.deepEqual(mergeGateRuns([pageCase, sheetCase], baseline), expected);
  const files = [baselineEntries(pageCase, 'TODO'), baselineEntries(sheetCase, 'TODO')];
  assert.deepEqual(mergeGateRuns(files, baseline), expected);
  assert.deepEqual(mergeGateRuns([pageCase, files[1]], baseline), expected);
});

test('R-UICHECK-4 item 5: the merge gives a new gate key one time, with its key', () => {
  const baseline = { findings: [{ check: 'axe', rule: 'image-alt', element: 'img', cause: 'Cause' }] };
  const files = [
    { findings: [
      { check: 'axe', rule: 'image-alt', element: 'img', cause: 'TODO' },
      { check: 'unnamed-control', rule: 'link', element: '', cause: 'TODO' },
    ] },
    { findings: [
      { check: 'unnamed-control', rule: 'link', element: '', cause: 'TODO' },
      { check: 'edge-cut', rule: '', element: 'x', cause: 'TODO' },
    ] },
  ];
  const found = mergeGateRuns(files, baseline);
  assert.deepEqual(found, [{ fault: 'unnamed-control', text: 'link', detail: '', fromEntries: true }]);
  assert.deepEqual(findingKey(found[0]), { check: 'unnamed-control', rule: 'link', element: '' });
  assert.deepEqual(mergeGateRuns([], { findings: [] }), []);
});
