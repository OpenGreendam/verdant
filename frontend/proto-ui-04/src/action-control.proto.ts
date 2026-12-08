import { definePrototype } from '@proto.ui/core/authoring';

export default definePrototype({
  name: 'verdant-action-control',
  setup(def) {
    const props = def.props.define({
      label: { type: 'string', default: '' },
      selected: { type: 'boolean', default: false },
      selectable: { type: 'boolean', default: false },
      disabled: { type: 'boolean', default: false },
      popupOpen: { type: 'boolean', default: false },
      tabStop: { type: 'boolean', default: true },
      authority: { type: 'string', default: '' },
    });

    const pressed = def.state.define<boolean>('pressed', { initialize: () => false });
    const focused = def.state.define<boolean>('focused', { initialize: () => false });
    const activationCount = def.state.define<number>('activationCount', { initialize: () => 0 });

    const visualPressed = def.derive(
      'visualPressed',
      (read) => !read.get(props.disabled) && (read.get(pressed) || read.get(props.popupOpen))
    );
    const proposedSelected = def.derive(
      'proposedSelected',
      (read) => read.get(props.selectable) && !read.get(props.selected)
    );
    const effectiveTabStop = def.derive(
      'effectiveTabStop',
      (read) => read.get(props.tabStop) && !read.get(props.disabled)
    );

    def.expose.state('label', props.label);
    def.expose.state('selected', props.selected);
    def.expose.state('selectable', props.selectable);
    def.expose.state('disabled', props.disabled);
    def.expose.state('pressed', pressed);
    def.expose.state('focused', focused);
    def.expose.state('visualPressed', visualPressed);
    def.expose.state('proposedSelected', proposedSelected);
    def.expose.state('effectiveTabStop', effectiveTabStop);
    def.expose.state('activationCount', activationCount);
    def.expose.state('authority', props.authority);

    const activated = def.expose.event<{ origin: string; selected: boolean }>('activated');
    const contextMenu = def.expose.event<{ origin: string; selected: boolean }>('contextMenu');
    const submitted = def.expose.event<{ label: string }>('submitted');
    const navigated = def.expose.event<{ index: number }>('navigated');

    const pointerDown = def.action('pointerDown', (run) => {
      if (run.get(props.disabled)) return;
      run.set(pressed, true);
    });

    const pointerUp = def.action('pointerUp', (run) => {
      if (!run.get(pressed)) return;
      run.set(pressed, false);
    });

    const setFocused = def.action('setFocused', (run, nextFocused: boolean) => {
      run.set(focused, nextFocused);
      if (!nextFocused && run.get(pressed)) {
        run.set(pressed, false);
      }
    });

    const activate = def.action('activate', (run, origin: string) => {
      run.set(pressed, false);
      if (run.get(props.disabled)) return;
      const nextSelected = run.get(props.selectable) && !run.get(props.selected);
      run.set(activationCount, run.get(activationCount) + 1);
      run.emit(activated, { origin, selected: nextSelected });
    });

    const contextActivate = def.action('contextActivate', (run, origin: string) => {
      if (run.get(props.disabled)) return;
      const nextSelected = run.get(props.selectable) && !run.get(props.selected);
      run.emit(contextMenu, { origin, selected: nextSelected });
    });

    const submit = def.action('submit', (run) => {
      if (run.get(props.disabled)) return;
      run.emit(submitted, { label: run.get(props.label) });
    });

    const navigate = def.action('navigate', (run, index: number) => {
      if (run.get(props.disabled)) return;
      run.emit(navigated, { index });
    });

    const reset = def.action('reset', (run) => {
      run.set(pressed, false);
    });

    const pressCommit = def.action('pressCommit', (run) => {
      run.set(pressed, false);
      if (run.get(props.disabled)) return;
      const nextSelected = run.get(props.selectable) && !run.get(props.selected);
      run.set(activationCount, run.get(activationCount) + 1);
      run.emit(activated, { origin: 'pointer', selected: nextSelected });
    });

    def.expose.action('pointerDown', pointerDown);
    def.expose.action('pointerUp', pointerUp);
    def.expose.action('setFocused', setFocused);
    def.expose.action('activate', activate);
    def.expose.action('contextActivate', contextActivate);
    def.expose.action('submit', submit);
    def.expose.action('navigate', navigate);
    def.expose.action('reset', reset);
    def.event.on('press.commit', pressCommit);

    return (renderer) =>
      renderer.el('button', {}, [renderer.get(props.label)]);
  },
});
