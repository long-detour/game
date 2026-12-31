// Compares two results of `?bench`. For the terrible ones only: two runs of the same build differ by
// a few per cent, so it takes a quarter more to be worth a word.
const MORE = 1.25;
// Smaller differences than this nobody feels, whatever they are in per cent.
const WORSE = {
  card: { name: 'graphics card, ms', least: 1 },
  own: { name: 'our own code, ms', least: 1 },
  longest: { name: 'longest frame, ms', least: 20 },
  late: { name: 'late frames', least: 10 },
  memory: { name: 'memory, MB', least: 50 },
};

/** What got much worse, one line each; and the table of everything. */
export function compare(before, after) {
  const worse = [];
  const lines = ['| place | what | before | after |', '|---|---|---:|---:|'];
  for (const [place, now] of Object.entries(after.scenes)) {
    const then = before.scenes[place];
    if (!then) continue;
    for (const [key, { name, least }] of Object.entries(WORSE)) {
      const [a, b] = [then[key], now[key]];
      if (a === undefined || b === undefined) continue;
      const bad = b > a * MORE && b - a > least;
      lines.push(`| ${place} | ${name} | ${a} | ${b}${bad ? ' **worse**' : ''} |`);
      if (bad) worse.push(`${place}: ${name} went from ${a} to ${b}.`);
    }
  }
  return { worse, table: lines.join('\n') };
}
