// Small parts that the pages of the menu are made of.

export const make = (parent, kind, props = {}) => parent.appendChild(Object.assign(document.createElement(kind), props));

/**
 * A line with a few things to choose from: left and right change it, and so does a click on one.
 * `now()` is the place of the chosen one, `pick(place)` changes it, and `words(place)` explains it.
 */
export function row({ name, options, now, pick, words }) {
  const element = document.createElement('div');
  element.className = 'row';
  element.tabIndex = 0;
  element.dataset.stop = '';
  element.setAttribute('role', 'radiogroup');
  element.setAttribute('aria-label', name);
  make(element, 'b', { textContent: name });
  const list = make(element, 'div', { className: 'options' });
  const all = options.map((textContent, i) => {
    const option = make(list, 'span', { textContent, id: `${name}-${textContent}`.replaceAll(' ', '-') });
    option.setAttribute('role', 'radio');
    option.addEventListener('click', () => { pick(i); mark(); });
    return option;
  });
  const said = words && make(element, 'small');
  const mark = () => {
    const at = now();
    all.forEach((option, i) => option.setAttribute('aria-checked', i === at));
    element.setAttribute('aria-activedescendant', all[at]?.id ?? '');
    if (said) said.textContent = words(at);
  };
  mark();
  const change = by => {
    const next = now() + by;
    if (!options[next]) return;
    pick(next);
    mark();
  };
  // Enter goes round: with two to choose from it's a switch.
  Object.assign(element, { change, ok: () => { pick((now() + 1) % options.length); mark(); } });
  return { element, mark };
}
