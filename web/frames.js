// What a drive was like, from the time between its frames. No page and no clock in here, so that
// `web/frames.test.mjs` can try it.
//
// A frame is `{ at, gap, own, where, shaders, buffers, textures, memory }`: seconds since the start, ms
// since the frame before, ms the game's own code ran in between, metres along the road, how many
// of each were made, and megabytes in use; and `card`, ms the graphics card worked, if it says so.

// 60 frames a second is 16.7 ms. A screen shows a late frame one whole beat later: 33 ms.
export const LATE = 25;
export const STUTTER = 50;

const mean = values => values.reduce((sum, value) => sum + value, 0) / (values.length || 1);
const middle = values => values.sort((a, b) => a - b)[values.length >> 1];
const rate = gap => 1000 / gap;

/** Frames a second on average, and of the slowest hundredth, and how many were late. */
export function sum(frames) {
  const gaps = frames.map(frame => frame.gap).sort((a, b) => b - a);
  return {
    frames: gaps.length,
    average: rate(mean(gaps)),
    slowest: rate(mean(gaps.slice(0, Math.ceil(gaps.length / 100)))),
    late: gaps.filter(gap => gap > LATE).length,
    stutters: gaps.filter(gap => gap > STUTTER).length,
    longest: gaps[0] ?? 0,
    own: mean(frames.map(frame => frame.own)),
    // The middle one, as one stutter has many reasons.
    card: middle(frames.map(frame => frame.card).filter(card => card !== undefined)),
    memory: frames.at(-1)?.memory,
  };
}

/**
 * How unevenly the car moves, cm: how much further or less far it goes from one frame to the next,
 * among frames that came on time. Half of them are below the first number, 19 of 20 below the second.
 * An average of 60 says nothing about it, but one sees it: the road beside the car trembles.
 */
export function uneven(frames) {
  const onTime = ({ gap }) => Math.abs(gap - 1000 / 60) < 1;
  const jumps = [];
  for (let i = 3; i < frames.length; i += 1) {
    const four = frames.slice(i - 3, i + 1);
    const [a, b, c] = four.slice(-3).map(({ where }) => where);
    const jump = Math.abs((c - b) - (b - a));
    // Put back on the road somewhere else: no movement at all.
    if (four.every(onTime) && jump < 2) jumps.push(jump * 100);
  }
  jumps.sort((a, b) => a - b);
  return [0.5, 0.95].map(share => jumps[Math.floor(jumps.length * share)]);
}

/** What happened in a late frame that could be the reason. */
export function reason({ gap, own, shaders, buffers, textures, names = [] }) {
  const made = [[shaders, 'shader'], [textures, 'texture'], [buffers, 'buffer']]
    .filter(([count]) => count)
    .map(([count, name]) => `${count} ${name}${count > 1 ? 's' : ''} made`);
  // The rest is the graphics card's, the browser's, or another program's.
  const whose = own > gap / 2 ? 'mostly our own code' : 'mostly not our own code';
  return [`${own.toFixed(1)} ms our own code, so ${whose}`, ...made, ...names].join('; ');
}

/** The whole drive in at most ten equal parts, to see whether it gets worse with time. */
export function parts(frames) {
  const long = (frames.at(-1)?.at ?? 0) - (frames[0]?.at ?? 0);
  const count = Math.min(10, Math.max(1, Math.round(long / 30)));
  const from = i => frames[0].at + long * i / count;
  return Array.from({ length: count }, (_, i) => {
    const mine = frames.filter(({ at }) => at >= from(i) && (at < from(i + 1) || i === count - 1));
    return { from: from(i), ...sum(mine) };
  });
}

export const worst = frames =>
  frames.filter(frame => frame.gap > LATE).sort((a, b) => b.gap - a.gap).slice(0, 10);

/** All of it as Markdown, to read and to paste into an issue. */
export function report(frames, about) {
  if (!frames.length) return 'No frames were counted: was the page hidden?';
  const { average, slowest, late, stutters, longest } = sum(frames);
  const [usual, most] = uneven(frames);
  const size = memory => (memory ? memory.toFixed(0) : '?');
  const lines = [
    `**${average.toFixed(1)} frames a second, ${slowest.toFixed(1)} in the slowest 1 %.** ` +
      `${late} of ${frames.length} frames came late (over ${LATE} ms), ${stutters} of them over ${STUTTER} ms; the longest took ${longest.toFixed(0)} ms.`,
    usual === undefined
      ? 'How evenly the car moves, this can\'t say: no four frames in a row came at a screen\'s pace.'
      : `From one frame on time to the next the car's way changes by ${usual.toFixed(1)} cm, and by ${most.toFixed(1)} cm in the worst twentieth. Even is below 0.5.`,
    about,
    '',
    '| from, s | average | slowest 1 % | late | our own code, ms | graphics card, ms | memory, MB |',
    '|---:|---:|---:|---:|---:|---:|---:|',
    ...parts(frames).map(part => `| ${part.from.toFixed(0)} | ${part.average.toFixed(1)} | ${part.slowest.toFixed(1)} | ${part.late} | ${part.own.toFixed(1)} | ${part.card?.toFixed(1) ?? '?'} | ${size(part.memory)} |`),
  ];
  const bad = worst(frames);
  if (bad.length) {
    lines.push('', '| the worst, ms | after, s | at metre | what happened in it |', '|---:|---:|---:|---|',
      ...bad.map(frame => `| ${frame.gap.toFixed(0)} | ${frame.at.toFixed(1)} | ${frame.where.toFixed(0)} | ${reason(frame)} |`));
  }
  return lines.join('\n');
}
