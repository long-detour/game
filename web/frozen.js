// For measuring only, with `?still=8&try=nowrites`: once the game stands still, nothing is written
// into the card's buffers any more, and what the card works out itself stays as it was. It draws the
// same picture from the same numbers. Are its frames shorter, they used to wait for each other.
const words = new URLSearchParams(location.search).getAll('try').join().split(',');
/** So many seconds after the game's first picture. */
const AFTER = 20;
const MAP_READ = 1;
let frozen = false;

const leave = (kind, name, unless = () => false) => {
  const call = kind.prototype[name];
  kind.prototype[name] = function (...what) {
    if (!frozen || unless(...what)) return call.apply(this, what);
  };
};
// What's read back, for the times: that goes on.
const readBack = (...what) => what.some(one => one?.usage & MAP_READ);
if (words.includes('nowrites')) {
  leave(GPUQueue, 'writeBuffer');
  leave(GPUCommandEncoder, 'clearBuffer');
  leave(GPUCommandEncoder, 'copyBufferToBuffer', readBack);
  leave(GPUComputePassEncoder, 'dispatchWorkgroups');
  leave(GPUComputePassEncoder, 'dispatchWorkgroupsIndirect');
}
let first;
requestAnimationFrame(function turn() {
  // Only the game's own frames count, not the loading.
  if (document.getElementById('loading')?.classList.contains('done')) first ??= performance.now();
  if (first && performance.now() - first > AFTER * 1000) {
    frozen = true;
    document.title = 'frozen';
    return;
  }
  requestAnimationFrame(turn);
});
