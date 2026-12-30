import { definePrototype, tw } from '@proto.ui/core/authoring';

const VARIANTS = [
  'scrim',
  'dialog',
  'alert',
  'toast',
  'menu',
  'spin',
  'spin-compact',
  'spin-plain',
  'switch',
  'card',
  'well',
  'badge',
  'linked',
  'check',
  'radio',
  'window',
  'window-full',
  'frame',
  'frame-edge',
  'key-white',
  'key-black',
  'hint',
  'pane',
  'bar',
  'bar-end',
  'header',
  'header-end',
  'lane',
  'lane-plot',
  'corner',
  'corner-end',
  'banner',
  'pill',
  'popup',
  'entry',
  'line',
  'line-upright',
  'graph',
  'ring',
  'thumb',
  'mark',
  'grip',
  'tick',
  'key-lit',
] as const;

/**
 * An area that holds other content, in the style of libadwaita.
 *
 * It has no meaning of its own: what it holds, such as a text input, names itself. `focused` and
 * `invalid` say what that content is doing, and `current` marks the switch or the check that is on,
 * the piano key that sounds, the window in front, the lane that is edited, the
 * point that has the focus and the zero of a scale.
 */
export default definePrototype({
  name: 'adw-surface',
  setup(def) {
    const props = def.props.define({
      variant: { type: 'enum', options: VARIANTS, default: 'dialog' },
      focused: { type: 'boolean', default: false },
      invalid: { type: 'boolean', default: false },
      current: { type: 'boolean', default: false },
      disabled: { type: 'boolean', default: false },
    });

    const variant = (name: (typeof VARIANTS)[number], style: string) =>
      def.rule({ when: (read) => read.get(props.variant) === name, style: tw(style) });
    variant('scrim', 'size-full flex items-center justify-center bg-scrim');
    variant('dialog', 'w-full bg-popover text-foreground rounded-dialog shadow-dialog');
    variant('alert', 'w-full bg-popover text-foreground rounded-dialog shadow-dialog p-alert');
    variant('toast', 'bg-toast text-on-toast rounded-toast shadow-dialog px-toast py-toast text-body');
    variant('menu', 'size-full bg-popover text-foreground rounded-dialog shadow-popover text-body');
    // The steps sit inside the box, so it keeps the same inset on every side of them.
    variant('spin', 'flex items-center w-full h-control bg-control rounded-control text-body');
    variant('spin-compact', 'flex items-center w-full h-control-compact bg-control rounded-control-compact text-body');
    variant('spin-plain', 'flex items-center w-full h-control rounded-control text-body');
    variant('switch', 'w-switch h-switch p-switch rounded-switch bg-switch');
    // Things that belong together, on the ground of a page.
    variant('card', 'w-full bg-card text-foreground rounded-card clip');
    // A quiet box in a card or a bar.
    variant('well', 'w-full bg-control rounded-control');
    variant('badge', 'px-badge py-badge bg-control text-secondary rounded-control-compact text-label');
    // The trough that joins segments into one control (AdwToggleGroup).
    variant('linked', 'flex items-center p-linked bg-control rounded-control');
    variant('check', 'flex items-center justify-center size-check bg-check rounded-control-compact');
    variant('radio', 'flex items-center justify-center size-check bg-check rounded-full');
    // A window inside the main one has the corners of a real window.
    variant('window', 'size-full bg-surface text-foreground rounded-dialog shadow-window');
    variant('window-full', 'size-full bg-surface text-foreground');
    // The main window where the desktop leaves its frame to it: what lies behind, and the edge on top.
    variant('frame', 'size-full bg-surface shadow-frame');
    variant('frame-edge', 'size-full edge-all');
    variant('key-white', 'size-full bg-key-white text-foreground edge-key rounded-key text-label');
    variant('key-black', 'size-full bg-key-black text-secondary edge-key rounded-key text-label');
    variant('hint', 'px-hint py-hint bg-hint text-on-hint rounded-control text-body');
    // The ground of a part of the main window, and the bars at its start and its end.
    variant('pane', 'size-full bg-surface text-foreground');
    variant('bar', 'size-full bg-surface edge-bottom');
    variant('bar-end', 'size-full bg-surface edge-top');
    variant('header', 'size-full bg-header edge-bottom');
    variant('header-end', 'size-full bg-header edge-top');
    // The head of a lane, and the corners above and below a column of heads.
    variant('lane', 'size-full bg-surface edge-right text-label');
    variant('lane-plot', 'size-full bg-plot edge-bottom edge-right');
    variant('corner', 'size-full bg-surface edge-bottom edge-right');
    variant('corner-end', 'size-full bg-surface edge-top edge-right');
    // A message in the flow of the window.
    variant('banner', 'w-full bg-control text-foreground text-body');
    variant('pill', 'px-pill py-badge bg-accent-soft text-accent rounded-full text-label');
    // Things that float at a note: the choices, and the box that is being written in.
    variant('popup', 'w-full bg-popover text-foreground edge-all rounded-control shadow-popover');
    variant('entry', 'size-full bg-popover text-foreground edge-accent rounded-control shadow-popover');
    variant('line', 'w-full h-line bg-line');
    variant('line-upright', 'h-full w-line bg-line');
    // The box of a drawing, and what lies on a drawing: the ring of the point that has the focus,
    // a step of a scale and the light on a piano key.
    variant('graph', 'size-full bg-view edge-all rounded-graph clip');
    variant('ring', 'size-full rounded-full');
    variant('tick', 'size-full bg-tick');
    variant('key-lit', 'size-full bg-key-lit');
    // The parts of a switch and a radio button, and the handle of a sheet.
    variant('thumb', 'size-full bg-thumb rounded-full');
    variant('mark', 'size-full bg-mark rounded-full');
    variant('grip', 'size-full bg-bar rounded-full');
    def.rule({
      when: (read) =>
        (read.get(props.variant) === 'pane' || read.get(props.variant) === 'lane') &&
        read.get(props.current),
      style: tw('bg-surface-selected'),
    });
    def.rule({
      when: (read) => read.get(props.variant) === 'entry' && read.get(props.invalid),
      style: tw('edge-warning'),
    });
    def.rule({
      when: (read) => read.get(props.variant) === 'window' && read.get(props.current),
      style: tw('shadow-window-front'),
    });
    def.rule({
      when: (read) =>
        (read.get(props.variant) === 'check' || read.get(props.variant) === 'radio') &&
        read.get(props.current),
      style: tw('bg-accent'),
    });
    def.rule({
      when: (read) =>
        (read.get(props.variant) === 'key-white' || read.get(props.variant) === 'key-black') &&
        read.get(props.current),
      style: tw('bg-accent'),
    });
    def.rule({
      when: (read) => read.get(props.variant) === 'badge' && read.get(props.invalid),
      style: tw('bg-error text-accent-foreground'),
    });
    def.rule({
      when: (read) => read.get(props.variant) === 'switch' && read.get(props.current),
      style: tw('bg-accent'),
    });
    def.rule({
      when: (read) => read.get(props.variant) === 'ring' && read.get(props.current),
      style: tw('edge-ring'),
    });
    def.rule({
      when: (read) => read.get(props.variant) === 'tick' && read.get(props.current),
      style: tw('bg-tick-current'),
    });
    def.rule({ when: (read) => read.get(props.focused), style: tw('ring-field') });
    def.rule({
      when: (read) =>
        read.get(props.invalid) &&
        read.get(props.variant) !== 'badge' &&
        read.get(props.variant) !== 'entry',
      style: tw('ring-invalid'),
    });
    def.rule({ when: (read) => read.get(props.disabled), style: tw('opacity-50') });

    return (renderer) => renderer.el('div', {}, [renderer.slot()]);
  },
});
