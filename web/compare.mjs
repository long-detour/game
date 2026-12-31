// node web/compare.mjs before.json after.json     two results of `?bench`, from the same computer
import { readFile } from 'node:fs/promises';
import { compare } from './compare.js';

const [before, after] = await Promise.all(process.argv.slice(2, 4).map(async file => JSON.parse(await readFile(file, 'utf8'))));
const { worse, table } = compare(before, after);
console.log(`${table}\n\n${worse.length ? worse.join('\n') : 'Nothing got much worse.'}`);
process.exit(worse.length ? 1 : 0);
