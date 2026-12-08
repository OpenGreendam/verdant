import { definePrototype } from '@proto.ui/core/authoring';

export default definePrototype({
  name: 'verdant-drag-source',
  setup(def) {
    const props = def.props.define({
      label: { type: 'string', default: '' },
      disabled: { type: 'boolean', default: false },
      authority: { type: 'string', default: '' },
    });

    const live = def.state.define<boolean>('live', { initialize: () => true });
    const activeToken = def.state.define<number>('activeToken', { initialize: () => 0 });
    const leaseAuthority = def.state.define<string>('leaseAuthority', { initialize: () => '' });
    const leaseGeneration = def.state.define<number>('leaseGeneration', { initialize: () => 0 });

    const dragging = def.derive('dragging', (read) => read.get(activeToken) !== 0);
    const canBegin = def.derive(
      'canBegin',
      (read) => read.get(live) && !read.get(props.disabled) && read.get(activeToken) === 0
    );
    const canChoose = def.derive(
      'canChoose',
      (read) => read.get(live) && !read.get(props.disabled)
    );

    def.expose.state('label', props.label);
    def.expose.state('disabled', props.disabled);
    def.expose.state('authority', props.authority);
    def.expose.state('live', live);
    def.expose.state('activeToken', activeToken);
    def.expose.state('leaseAuthority', leaseAuthority);
    def.expose.state('leaseGeneration', leaseGeneration);
    def.expose.state('dragging', dragging);
    def.expose.state('canBegin', canBegin);
    def.expose.state('canChoose', canChoose);

    const dragStarted = def.expose.event<{ token: number; generation: number }>('dragStarted');
    const dragAccepted = def.expose.event<{ token: number }>('dragAccepted');
    const dragEnded = def.expose.event<{ token: number; reason: string }>('dragEnded');
    const chooserRequested = def.expose.event<{ label: string }>('chooserRequested');

    const begin = def.action('begin', (run, token: number, generation: number, authority: string) => {
      if (!run.get(live) || run.get(props.disabled) || run.get(activeToken) !== 0) return;
      if (token === 0) return;
      run.set(activeToken, token);
      run.set(leaseAuthority, authority);
      run.set(leaseGeneration, generation);
      run.emit(dragStarted, { token, generation });
    });

    const accept = def.action('accept', (run, token: number, authority: string) => {
      if (!run.get(live) || run.get(activeToken) !== token || token === 0) return;
      if (run.get(leaseAuthority) !== authority || run.get(props.authority) !== authority) return;
      run.set(activeToken, 0);
      run.set(leaseAuthority, '');
      run.set(leaseGeneration, 0);
      run.emit(dragAccepted, { token });
    });

    const end = def.action('end', (run, token: number, reason: string) => {
      if (run.get(activeToken) !== token || token === 0) return;
      run.set(activeToken, 0);
      run.set(leaseAuthority, '');
      run.set(leaseGeneration, 0);
      run.emit(dragEnded, { token, reason });
    });

    const invalidateAuthority = def.action('invalidateAuthority', (run, nextAuthority: string) => {
      const current = run.get(activeToken);
      if (current === 0 || run.get(leaseAuthority) === nextAuthority) return;
      run.set(activeToken, 0);
      run.set(leaseAuthority, '');
      run.set(leaseGeneration, 0);
      run.emit(dragEnded, { token: current, reason: 'authority-changed' });
    });

    const triggerChooser = def.action('triggerChooser', (run) => {
      if (!run.get(live) || run.get(props.disabled)) return;
      run.emit(chooserRequested, { label: run.get(props.label) });
    });

    const retire = def.action('retire', (run) => {
      run.set(live, false);
      const current = run.get(activeToken);
      if (current !== 0) {
        run.set(activeToken, 0);
        run.set(leaseAuthority, '');
        run.set(leaseGeneration, 0);
        run.emit(dragEnded, { token: current, reason: 'retired' });
      }
    });

    def.expose.action('begin', begin);
    def.expose.action('accept', accept);
    def.expose.action('end', end);
    def.expose.action('invalidateAuthority', invalidateAuthority);
    def.expose.action('triggerChooser', triggerChooser);
    def.expose.action('retire', retire);
    def.event.on('press.commit', triggerChooser);

    return (renderer) => renderer.el('button', {}, [renderer.get(props.label)]);
  },
});
