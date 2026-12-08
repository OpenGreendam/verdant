import { definePrototype } from '@proto.ui/core/authoring';

export default definePrototype({
  name: 'verdant-overlay-control',
  setup(def) {
    const props = def.props.define({
      label: { type: 'string', default: '' },
      open: { type: 'boolean', default: true },
      trapFocus: { type: 'boolean', default: true },
      closeOnEscape: { type: 'boolean', default: true },
      closeOnOutsidePress: { type: 'boolean', default: false },
      hasDefaultChoice: { type: 'boolean', default: false },
      defaultChoice: { type: 'number', default: 0 },
      cancelChoice: { type: 'number', default: 0 },
      authority: { type: 'string', default: '' },
    });

    const wasOpen = def.state.define<boolean>('wasOpen', { initialize: () => false });
    const retired = def.state.define<boolean>('retired', { initialize: () => false });
    const hasLastChoice = def.state.define<boolean>('hasLastChoice', { initialize: () => false });
    const lastChoice = def.state.define<number>('lastChoice', { initialize: () => 0 });

    const interactive = def.derive(
      'interactive',
      (read) => read.get(props.open) && !read.get(retired)
    );

    def.expose.state('label', props.label);
    def.expose.state('open', props.open);
    def.expose.state('trapFocus', props.trapFocus);
    def.expose.state('closeOnEscape', props.closeOnEscape);
    def.expose.state('closeOnOutsidePress', props.closeOnOutsidePress);
    def.expose.state('hasDefaultChoice', props.hasDefaultChoice);
    def.expose.state('defaultChoice', props.defaultChoice);
    def.expose.state('cancelChoice', props.cancelChoice);
    def.expose.state('authority', props.authority);
    def.expose.state('wasOpen', wasOpen);
    def.expose.state('retired', retired);
    def.expose.state('hasLastChoice', hasLastChoice);
    def.expose.state('lastChoice', lastChoice);
    def.expose.state('interactive', interactive);

    const opened = def.expose.event<{ authority: string }>('opened');
    const closed = def.expose.event<{ authority: string }>('closed');
    const dismissRequested = def.expose.event<{ reason: string; choice: number }>(
      'dismissRequested'
    );
    const responded = def.expose.event<{ index: number; authority: string }>('responded');

    const syncOpen = def.action('syncOpen', (run, nextOpen: boolean) => {
      const prevOpen = run.get(wasOpen);
      const auth = run.get(props.authority);
      if (nextOpen && !prevOpen) {
        run.set(wasOpen, true);
        run.set(retired, false);
        run.set(hasLastChoice, false);
        run.emit(opened, { authority: auth });
      } else if (!nextOpen && prevOpen) {
        run.set(wasOpen, false);
        run.set(retired, true);
        run.emit(closed, { authority: auth });
      }
    });

    const choose = def.action('choose', (run, index: number, authority: string) => {
      if (run.get(retired) || run.get(props.authority) !== authority) return;
      run.set(hasLastChoice, true);
      run.set(lastChoice, index);
      run.emit(responded, { index, authority });
    });

    const cancel = def.action('cancel', (run, reason: string, authority: string) => {
      if (run.get(retired) || run.get(props.authority) !== authority) return;
      const choice = run.get(props.cancelChoice);
      run.set(hasLastChoice, true);
      run.set(lastChoice, choice);
      run.emit(dismissRequested, { reason, choice });
      run.emit(responded, { index: choice, authority });
    });

    const submit = def.action('submit', (run, authority: string) => {
      if (run.get(retired) || run.get(props.authority) !== authority) return;
      if (!run.get(props.hasDefaultChoice)) return;
      const choice = run.get(props.defaultChoice);
      run.set(hasLastChoice, true);
      run.set(lastChoice, choice);
      run.emit(responded, { index: choice, authority });
    });

    const retire = def.action('retire', (run) => {
      run.set(retired, true);
      if (run.get(wasOpen)) {
        run.set(wasOpen, false);
        run.emit(closed, { authority: run.get(props.authority) });
      }
    });

    def.expose.action('syncOpen', syncOpen);
    def.expose.action('choose', choose);
    def.expose.action('cancel', cancel);
    def.expose.action('submit', submit);
    def.expose.action('retire', retire);

    return (renderer) => renderer.el('section', {}, [renderer.get(props.label)]);
  },
});
