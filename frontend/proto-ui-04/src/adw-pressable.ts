import {
  asAccessible,
  asFocusable,
  asTrigger,
  type Definition,
  type ReadContext,
  tw,
} from '@proto.ui/core/authoring';
import { setupMenuRequest } from './adw-menu-request';

const VARIANTS = ['bare', 'default', 'suggested', 'destructive', 'caution', 'flat', 'segment', 'close'] as const;
const SIZES = ['bare', 'default', 'compact', 'icon', 'icon-compact', 'mini', 'tile', 'row', 'card', 'inline', 'strip', 'caption', 'caption-wide'] as const;
const ROLES = [
  'button',
  'switch',
  'checkbox',
  'tab',
  'radio',
  'menuitem',
  'combobox',
  'option',
] as const;

/**
 * Every pressable control of the editor, in the style of libadwaita.
 *
 * `variant` is what the press means, `size` is where it sits, and `selected` is whether the thing
 * it stands for is on. The `bare` choices leave paint or measure to the caller, for controls that
 * are part of a drawing. With `menu` the control has a context menu as well. With `disc` the state shows on a round part inside the control.
 */
export function setupPressable(def: Definition, selectable: boolean, disc = false) {
  asTrigger();
  const props = def.props.define({
    label: { type: 'string', default: '' },
    role: { type: 'enum', options: ROLES, default: 'button' },
    variant: { type: 'enum', options: VARIANTS, default: 'bare' },
    size: { type: 'enum', options: SIZES, default: 'bare' },
    selected: { type: 'boolean', default: false },
    disabled: { type: 'boolean', default: false },
    popupOpen: { type: 'boolean', default: false },
    tabStop: { type: 'boolean', default: true },
    menu: { type: 'boolean', default: false },
  });
  setupMenuRequest(def, (read) => read.get(props.menu) && !read.get(props.disabled));

  const hovered = def.state.define<boolean>('hovered', { initialize: () => false });
  const pressed = def.state.define<boolean>('pressed', { initialize: () => false });
  const focus = asFocusable();
  focus.configure({ disabled: props.disabled, participates: props.tabStop });

  const held = def.derive(
    'held',
    (read) => !read.get(props.disabled) && (read.get(pressed) || read.get(props.popupOpen))
  );
  const lit = def.derive('lit', (read) => !read.get(props.disabled) && read.get(hovered));

  const activated = def.expose.event<{ selected: boolean }>('activated');
  const release = def.action('release', (run) => {
    run.set(hovered, false);
    run.set(pressed, false);
  });
  const activate = def.action('activate', (run) => {
    if (run.get(props.disabled)) return;
    run.set(pressed, false);
    run.emit(activated, { selected: selectable && !run.get(props.selected) });
  });

  const accessible = asAccessible();
  accessible.role(props.role);
  accessible.name(props.label);
  accessible.state('disabled', props.disabled);
  if (selectable) accessible.state('selected', props.selected);
  accessible.action('activate', activate);

  def.observe(props.disabled, release);
  def.lifecycle.onUnmounted(release);
  def.event.on('pointer.enter', def.action('enter', (run) => run.set(hovered, true)));
  def.event.on('pointer.leave', release);
  def.event.on('pointer.cancel', release);
  def.event.on('press.cancel', release);
  def.event.on('pointer.down', def.action('down', (run) => run.set(pressed, true)));
  def.event.on('pointer.up', def.action('up', (run) => run.set(pressed, false)));
  def.event.on('press.commit', activate);
  // Space and Enter press the control that has the focus and never reach what is behind it.
  def.event.onGlobal('key.down', def.action('claimPressKey', () => {}), {
    preventDefault: (read, event) =>
      read.get(focus.focused) && (event.key === ' ' || event.key === 'Enter'),
  });

  def.expose.state('held', held);
  def.expose.state('hovered', lit);
  def.expose.state('focused', focus.focused);
  def.expose.method('focusSelf', focus.focusSelf);

  const size = (name: (typeof SIZES)[number], style: string) =>
    def.rule({ when: (read) => read.get(props.size) === name, style: tw(style) });
  size('default', 'h-control px-control-text rounded-control text-body');
  size('compact', 'h-control-compact px-control-compact rounded-control-compact text-body');
  size('icon', 'size-control rounded-control');
  size('icon-compact', 'size-control-compact rounded-control-compact');
  size('mini', 'size-control-mini rounded-control-compact text-label');
  size('tile', 'w-tile py-tile rounded-control');
  size('row', 'min-h-row px-row w-full rounded-row text-body');
  // The content of these sets the height.
  size('card', 'px-card py-card w-full rounded-control');
  size('inline', 'px-inline rounded-inline text-body');
  // An icon in a bar that is only as high as a scrollbar.
  size('strip', 'size-strip rounded-inline');

  size('caption', 'flex items-center justify-center w-caption h-full');
  // The cell that Windows gives to a button of a window.
  size('caption-wide', 'w-caption-wide h-full');

  def.rule({
    when: (read) => read.get(props.variant) !== 'bare',
    style: tw('flex items-center justify-center text-foreground'),
  });
  def.rule({
    when: (read) => read.get(props.variant) === 'default',
    style: tw('bg-control font-control'),
  });
  def.rule({
    when: (read) => read.get(props.variant) === 'default' && read.get(lit),
    style: tw('bg-control-hover'),
  });
  def.rule({
    when: (read) =>
      read.get(props.variant) === 'default' && (read.get(held) || read.get(props.selected)),
    style: tw('bg-control-active'),
  });
  def.rule({
    // A radio or a check shows the choice itself.
    when: (read) =>
      read.get(props.variant) === 'flat' &&
      read.get(props.selected) &&
      read.get(props.role) !== 'radio' &&
      read.get(props.role) !== 'checkbox',
    style: tw('bg-flat-selected'),
  });
  def.rule({
    when: (read) => read.get(props.variant) === 'caution',
    style: tw('bg-warning text-on-warning font-control'),
  });
  const quiet = (read: ReadContext) =>
    read.get(props.variant) === 'flat' ||
    (read.get(props.variant) === 'segment' && !read.get(props.selected));
  def.rule({
    when: (read) => read.get(props.variant) === 'segment' && read.get(props.selected),
    style: tw('bg-raised shadow-raised'),
  });
  def.rule({
    when: (read) => quiet(read) && read.get(lit),
    style: tw('bg-flat-hover'),
  });
  def.rule({
    when: (read) => quiet(read) && read.get(held),
    style: tw('bg-flat-active'),
  });
  def.rule({
    when: (read) => read.get(props.variant) === 'close' && read.get(lit),
    style: tw('bg-close text-accent-foreground'),
  });
  def.rule({
    when: (read) => read.get(props.variant) === 'suggested',
    style: tw('bg-accent text-accent-foreground font-control'),
  });
  def.rule({
    when: (read) => read.get(props.variant) === 'destructive',
    style: tw('bg-destructive text-accent-foreground font-control'),
  });
  for (const variant of ['suggested', 'destructive'] as const) {
    const fill = variant === 'suggested' ? 'accent' : 'destructive';
    def.rule({
      when: (read) => read.get(props.variant) === variant && read.get(lit),
      style: tw(`bg-${fill}-hover`),
    });
    def.rule({
      when: (read) => read.get(props.variant) === variant && read.get(held),
      style: tw(`bg-${fill}-active`),
    });
  }
  def.rule({ when: (read) => read.get(focus.focusVisible), style: tw('ring-focus') });
  def.rule({ when: (read) => read.get(props.disabled), style: tw('opacity-50') });

  if (disc) {
    const part = def.derive('part', (read) => {
      if (read.get(held)) return tw('flex items-center justify-center size-disc rounded-full bg-disc-active');
      if (read.get(lit)) return tw('flex items-center justify-center size-disc rounded-full bg-disc-hover');
      return tw('flex items-center justify-center size-disc rounded-full bg-disc');
    });
    return (renderer) =>
      renderer.el('button', {}, [renderer.el('div', { style: renderer.get(part) }, [renderer.slot()])]);
  }
  return (renderer) => renderer.el('button', {}, [renderer.slot()]);
}
