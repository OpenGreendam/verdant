import { definePrototype, tw } from '@proto.ui/core/authoring';

function left(top: number) {
  if (top <= 0.02) return tw('absolute meter-fill-y scale-top-[var(--pui-left)] bg-error');
  if (top < 5.02) return tw('absolute meter-fill-y scale-top-[var(--pui-left)] bg-meter-high');
  return tw('absolute meter-fill-y scale-top-[var(--pui-left)] bg-meter-low');
}

function right(top: number) {
  if (top <= 0.02) return tw('absolute meter-fill-y scale-top-[var(--pui-right)] bg-error');
  if (top < 5.02) return tw('absolute meter-fill-y scale-top-[var(--pui-right)] bg-meter-high');
  return tw('absolute meter-fill-y scale-top-[var(--pui-right)] bg-meter-low');
}

function lamp(top: number) {
  return top <= 0.02 ? tw('absolute meter-lamp bg-error') : tw('absolute meter-lamp bg-plot');
}

/**
 * How loud the two sides of a sound are.
 *
 * `left` and `right` say where the bar ends, from 0 at the top, which is full scale, to 100 at
 * -60 dB. The bar changes its colour 3 dB below full scale. The lamp above it lights where the
 * sound clips. `line` shows the louder side alone, along the head of a track.
 */
export default definePrototype({
  name: 'adw-meter',
  setup(def) {
    const props = def.props.define({
      line: { type: 'boolean', default: false },
      left: { type: 'number', default: 100 },
      right: { type: 'number', default: 100 },
    });
    def.expose.state('left', props.left);
    def.expose.state('right', props.right);
    // The room right of the bar begins here.
    const louder = def.derive('louder', (read) =>
      read.get(props.left) < read.get(props.right)
        ? 100 - read.get(props.left)
        : 100 - read.get(props.right)
    );
    def.expose.state('louder', louder);

    def.rule({ when: () => true, style: tw('relative size-full') });
    def.rule({ when: (read) => read.get(props.line), style: tw('bg-control') });
    def.rule({
      when: (read) => !read.get(props.line),
      style: tw('flex justify-center gap-meter'),
    });

    const lineStyle = def.derive('lineStyle', (read) =>
      read.get(props.line)
        ? tw('absolute meter-fill-x scale-right-[var(--pui-louder)] bg-meter-low')
        : tw('hidden')
    );
    const columnStyle = def.derive('columnStyle', (read) =>
      read.get(props.line) ? tw('hidden') : tw('relative w-meter h-full')
    );
    const leftLamp = def.derive('leftLamp', (read) => lamp(read.get(props.left)));
    const rightLamp = def.derive('rightLamp', (read) => lamp(read.get(props.right)));
    const leftFill = def.derive('leftFill', (read) => left(read.get(props.left)));
    const rightFill = def.derive('rightFill', (read) => right(read.get(props.right)));

    return (renderer) =>
      renderer.el('div', {}, [
        renderer.el('div', { style: renderer.get(lineStyle) }),
        renderer.el('div', { style: renderer.get(columnStyle) }, [
          renderer.el('div', { style: renderer.get(leftLamp) }),
          renderer.el('div', { style: tw('absolute meter-way bg-plot') }, [
            renderer.el('div', { style: renderer.get(leftFill) }),
          ]),
        ]),
        renderer.el('div', { style: renderer.get(columnStyle) }, [
          renderer.el('div', { style: renderer.get(rightLamp) }),
          renderer.el('div', { style: tw('absolute meter-way bg-plot') }, [
            renderer.el('div', { style: renderer.get(rightFill) }),
          ]),
        ]),
      ]);
  },
});
