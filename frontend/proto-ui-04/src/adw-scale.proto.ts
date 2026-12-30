import { definePrototype, tw } from '@proto.ui/core/authoring';

const SHAPES = ['horizontal', 'vertical', 'scrollbar', 'splitter-x', 'splitter-y'] as const;

function trough(shape: string) {
  if (shape === 'horizontal') return tw('absolute scale-trough-x bg-trough rounded-trough');
  if (shape === 'vertical') return tw('absolute scale-trough-y bg-trough rounded-trough');
  if (shape === 'scrollbar') return tw('absolute scale-all bg-scrollbar');
  return tw('hidden');
}

function fill(shape: string, start: number, end: number) {
  if (start >= end) return tw('hidden');
  if (shape === 'horizontal')
    // From the end of the trough, which lies outside the way of the thumb.
    return start === 0
      ? tw('absolute scale-fill-x scale-lead-x scale-right-[var(--pui-end)] bg-accent rounded-trough')
      : tw(
          'absolute scale-fill-x scale-left-[var(--pui-start)] scale-right-[var(--pui-end)] bg-accent'
        );
  if (shape === 'vertical')
    return tw('absolute scale-fill-y scale-top-[var(--pui-start)] bg-accent rounded-trough');
  return tw('hidden');
}

function thumb(shape: string, lit: boolean, active: boolean) {
  if (shape === 'horizontal')
    return tw('absolute scale-thumb-x scale-left-[var(--pui-at)] bg-thumb rounded-full');
  if (shape === 'vertical')
    return tw('absolute scale-thumb-y scale-top-[var(--pui-at)] bg-thumb rounded-full');
  if (shape === 'scrollbar')
    return active
      ? tw('absolute scale-bar scale-left-[var(--pui-at)] scale-width-[var(--pui-extent)] bg-bar-active')
      : lit
        ? tw('absolute scale-bar scale-left-[var(--pui-at)] scale-width-[var(--pui-extent)] bg-bar-hover')
        : tw('absolute scale-bar scale-left-[var(--pui-at)] scale-width-[var(--pui-extent)] bg-bar');
  if (shape === 'splitter-x')
    return active
      ? tw('absolute scale-line-x-active bg-accent')
      : lit
        ? tw('absolute scale-line-x bg-accent')
        : tw('absolute scale-line-x bg-line');
  return active
    ? tw('absolute scale-line-y-active bg-accent')
    : lit
      ? tw('absolute scale-line-y bg-accent')
      : tw('absolute scale-line-y bg-line');
}

/**
 * The picture of a value that a hand moves along a line, in the style of libadwaita: a slider, a
 * fader, a scrollbar or the edge between two panes.
 *
 * All places are shares of the way from 0 to 100, from the left or from the top. The highlight
 * goes from `start` to `end`, the thumb stands `at` and is `extent` long in a scrollbar.
 * `verdant-continuous-control` owns the value and the gesture. The slot lies under the picture, for
 * a printed scale.
 */
export default definePrototype({
  name: 'adw-scale',
  setup(def) {
    const props = def.props.define({
      shape: { type: 'enum', options: SHAPES, default: 'horizontal' },
      at: { type: 'number', default: 0 },
      start: { type: 'number', default: 0 },
      end: { type: 'number', default: 0 },
      extent: { type: 'number', default: 0 },
      active: { type: 'boolean', default: false },
      focused: { type: 'boolean', default: false },
    });
    def.expose.state('at', props.at);
    def.expose.state('start', props.start);
    def.expose.state('end', props.end);
    def.expose.state('extent', props.extent);

    const hovered = def.state.define<boolean>('hovered', { initialize: () => false });
    const leave = def.action('leave', (run) => run.set(hovered, false));
    def.event.on('pointer.enter', def.action('enter', (run) => run.set(hovered, true)));
    def.event.on('pointer.leave', leave);
    def.event.on('pointer.cancel', leave);
    def.lifecycle.onUnmounted(leave);

    def.rule({ when: () => true, style: tw('relative size-full rounded-inline') });
    def.rule({
      when: (read) => read.get(props.shape) === 'splitter-x',
      style: tw('cursor-ew-resize'),
    });
    def.rule({
      when: (read) => read.get(props.shape) === 'splitter-y',
      style: tw('cursor-ns-resize'),
    });
    def.rule({
      when: (read) =>
        read.get(props.focused) &&
        read.get(props.shape) !== 'splitter-x' &&
        read.get(props.shape) !== 'splitter-y',
      style: tw('ring-focus'),
    });

    const way = def.derive('way', (read) =>
      read.get(props.shape) === 'horizontal'
        ? tw('absolute scale-way-x')
        : read.get(props.shape) === 'vertical'
          ? tw('absolute scale-way-y')
          : tw('absolute scale-all')
    );
    const troughStyle = def.derive('troughStyle', (read) => trough(read.get(props.shape)));
    const fillStyle = def.derive('fillStyle', (read) =>
      fill(read.get(props.shape), read.get(props.start), read.get(props.end))
    );
    const thumbStyle = def.derive('thumbStyle', (read) =>
      thumb(
        read.get(props.shape),
        read.get(hovered),
        read.get(props.active) || read.get(props.focused)
      )
    );

    return (renderer) =>
      renderer.el('div', {}, [
        renderer.slot(),
        renderer.el('div', { style: renderer.get(troughStyle) }),
        renderer.el('div', { style: renderer.get(way) }, [
          renderer.el('div', { style: renderer.get(fillStyle) }),
          renderer.el('div', { style: renderer.get(thumbStyle) }),
        ]),
      ]);
  },
});
