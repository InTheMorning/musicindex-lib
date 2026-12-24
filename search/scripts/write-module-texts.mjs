import { readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import process from 'node:process';
import { fileURLToPath } from 'node:url';

const catalogFolder = new URL('../../language/texts/', import.meta.url);
const moduleFile = new URL('../web/query-text.mjs', import.meta.url);
const begin = '// BEGIN TEXTS';
const end = '// END TEXTS';

export function moduleTextBlock(source) {
  const first = source.indexOf(begin + '\n');
  const last = source.indexOf('\n' + end, first + begin.length);
  if (first < 0 || last < 0) throw new Error('Put the text block between the two markers.');
  return source.slice(first, last + 1 + end.length);
}

// Parses text, named values, NUMBER and PLURAL selectors.
function pattern(source, fail) {
  const parts = [];
  let start = 0;
  while (start < source.length) {
    const next = source.slice(start).search(/[{}]/);
    if (next < 0) {
      parts.push(source.slice(start));
      break;
    }
    const open = start + next;
    if (source[open] !== '{') fail('Unexpected closing brace.');
    if (open > start) parts.push(source.slice(start, open));
    let depth = 1;
    let close = open + 1;
    for (; close < source.length && depth > 0; close += 1) {
      if (source[close] === '{') depth += 1;
      if (source[close] === '}') depth -= 1;
    }
    if (depth !== 0) fail('Missing closing brace.');
    parts.push(placeable(source.slice(open + 1, close - 1).trim(), fail));
    start = close;
  }
  if (parts.length === 0) fail('Missing message text.');
  return parts.length === 1 && typeof parts[0] === 'string' ? parts[0] : parts;
}

function placeable(source, fail) {
  const value = /^\$([a-zA-Z][\w-]*)$/.exec(source);
  if (value) return { value: value[1] };
  const number = /^NUMBER\(\s*\$([a-zA-Z][\w-]*)\s*\)$/.exec(source);
  if (number) return { number: number[1] };
  const selector = /^PLURAL\(\s*\$([a-zA-Z][\w-]*)\s*\)\s*-> *\n/.exec(source);
  if (!selector) fail('Use a named value, NUMBER or a PLURAL selector.');
  const variants = [];
  let depth = 0;
  for (const line of source.slice(selector[0].length).split('\n')) {
    const variant = depth === 0 && /^\s*(\*?)\[(zero|one|two|few|many|other)\]\s*(.*)$/.exec(line);
    if (variant) {
      variants.push({ key: variant[2], fallback: variant[1] !== '', lines: [variant[3]] });
    } else {
      if (variants.length === 0 || (depth === 0 && /^\s*\*?\[/.test(line))) {
        fail('Use a plural category for each variant.');
      }
      variants.at(-1).lines.push(line);
    }
    for (const brace of line.match(/[{}]/g) ?? []) depth += brace === '{' ? 1 : -1;
  }
  const fallback = variants.filter((variant) => variant.fallback);
  if (fallback.length !== 1 || new Set(variants.map(({ key }) => key)).size !== variants.length) {
    fail('Use distinct variants and one default variant.');
  }
  return {
    plural: selector[1],
    fallback: fallback[0].key,
    variants: Object.fromEntries(variants.map(({ key, lines }) => [key, pattern(patternText(lines), fail)])),
  };
}

function patternText([first, ...rest]) {
  const indents = rest.filter((line) => line.trim()).map((line) => /^ */.exec(line)[0].length);
  const indent = indents.length === 0 ? 0 : Math.min(...indents);
  return [first, ...rest.map((line) => line.slice(indent))].join('\n').trim();
}

export function readModuleMessages(source, file) {
  const messages = {};
  let key;
  let lines;
  const fail = (reason) => { throw new Error(`${file}: ${key}: ${reason}`); };
  const finish = () => {
    if (lines === undefined) return;
    if (Object.hasOwn(messages, key)) fail('Use each message key one time.');
    messages[key] = pattern(patternText(lines), fail);
    lines = undefined;
  };
  for (const line of source.split(/\r?\n/)) {
    if (lines !== undefined && (line.trim() === '' || /^ +/.test(line))) {
      if (/^ +\./.test(line)) fail('Message attributes are unsupported.');
      lines.push(line);
      continue;
    }
    finish();
    const entry = /^((?:search|kind)-[a-zA-Z0-9_-]+)\s*= *(.*)$/.exec(line);
    if (entry) {
      [, key] = entry;
      lines = [entry[2]];
    } else if (/^(?:search|kind)-/.test(line)) {
      throw new Error(`${file}: Invalid message: ${line}`);
    }
  }
  finish();
  return messages;
}

export function writeModuleTextBlock() {
  const tags = readdirSync(catalogFolder).filter((name) => name.endsWith('.ftl')).sort();
  const catalogs = tags.flatMap((file) => {
    const source = readFileSync(new URL(file, catalogFolder), 'utf8');
    const messages = Object.entries(readModuleMessages(source, file));
    if (messages.length === 0) return [];
    const lines = messages.map(([key, value]) => `    ${JSON.stringify(key)}: ${JSON.stringify(value)},`);
    return [`  ${JSON.stringify(file.slice(0, -4))}: {\n${lines.join('\n')}\n  },`];
  });
  return [begin, 'const TEXTS = {', ...catalogs, '};', end].join('\n');
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const source = readFileSync(moduleFile, 'utf8');
  const block = writeModuleTextBlock();
  writeFileSync(moduleFile, source.replace(moduleTextBlock(source), () => block));
}
