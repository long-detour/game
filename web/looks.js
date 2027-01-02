// `?looks=looks/`: the shaders are read from that folder beside the page instead of from the game,
// so that trying a change to one needs no build. Put the files of game/src/look/*.wesl there. Their
// names come from the server's list of the folder; where a server shows none, an index.html in it
// that names them does. See game/src/look/mod.rs.
export const namesIn = list => [...new Set(list.match(/\b\w+\.wesl\b/g) ?? [])].sort();

const text = async address => {
  const answer = await fetch(address, { cache: 'no-store' });
  if (!answer.ok) throw new Error(`${address} isn't there`);
  return answer.text();
};

// Name, text, name, text …
export const read = async folder => {
  const from = new URL(folder.replace(/\/?$/, '/'), location.href);
  // Nobody's link makes the game run what lies somewhere else.
  if (from.origin !== location.origin) throw new Error('looks= is a folder on this server');
  const names = namesIn(await text(from));
  if (!names.length) throw new Error(`No .wesl files in ${from}`);
  const texts = await Promise.all(names.map(name => text(new URL(name, from))));
  console.info(`Shaders from ${from}: ${names.join(', ')}`);
  return names.flatMap((name, at) => [name, texts[at]]);
};
