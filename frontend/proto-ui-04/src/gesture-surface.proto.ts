import { definePrototype } from '@proto.ui/core/authoring';

export default definePrototype({
  name: 'verdant-gesture-surface',
  setup(def) {
    const props = def.props.define({
      label: { type: 'string', default: '' },
      commandMode: { type: 'string', default: '' },
      disabled: { type: 'boolean', default: false },
      attached: { type: 'boolean', default: false },
      threshold: { type: 'number', default: 0 },
      authority: { type: 'string', default: '' },
    });

    const phase = def.state.define<string>('phase', { initialize: () => 'idle' });
    const pointerKind = def.state.define<string>('pointerKind', { initialize: () => '' });
    const lease = def.state.define<number>('lease', { initialize: () => 0 });
    const operation = def.state.define<string>('operation', { initialize: () => '' });
    const axis = def.state.define<string>('axis', { initialize: () => '' });
    const originX = def.state.define<number>('originX', { initialize: () => 0 });
    const originY = def.state.define<number>('originY', { initialize: () => 0 });
    const freeTime = def.state.define<boolean>('freeTime', { initialize: () => false });
    const focused = def.state.define<boolean>('focused', { initialize: () => false });

    const active = def.derive('active', (read) => read.get(phase) !== 'idle');
    const dragging = def.derive('dragging', (read) => read.get(phase) === 'dragging');
    const canBegin = def.derive(
      'canBegin',
      (read) => read.get(props.attached) && !read.get(props.disabled) && read.get(phase) === 'idle'
    );

    def.expose.state('label', props.label);
    def.expose.state('commandMode', props.commandMode);
    def.expose.state('disabled', props.disabled);
    def.expose.state('attached', props.attached);
    def.expose.state('threshold', props.threshold);
    def.expose.state('authority', props.authority);
    def.expose.state('phase', phase);
    def.expose.state('pointerKind', pointerKind);
    def.expose.state('lease', lease);
    def.expose.state('operation', operation);
    def.expose.state('axis', axis);
    def.expose.state('originX', originX);
    def.expose.state('originY', originY);
    def.expose.state('freeTime', freeTime);
    def.expose.state('focused', focused);
    def.expose.state('active', active);
    def.expose.state('dragging', dragging);
    def.expose.state('canBegin', canBegin);

    const contactStarted = def.expose.event<{
      pointerKind: string;
      lease: number;
      x: number;
      y: number;
    }>('contactStarted');
    const contactDragging = def.expose.event<{ pointerKind: string; lease: number }>(
      'contactDragging'
    );
    const contactFinished = def.expose.event<{ pointerKind: string; lease: number }>(
      'contactFinished'
    );
    const contactCanceled = def.expose.event<{ lease: number; reason: string }>('contactCanceled');
    const commandRequested = def.expose.event<{ command: string }>('commandRequested');

    const begin = def.action(
      'begin',
      (run, kind: string, nextLease: number, x: number, y: number) => {
        if (!run.get(props.attached) || run.get(props.disabled) || run.get(phase) !== 'idle') {
          return;
        }
        run.set(phase, 'pressed');
        run.set(pointerKind, kind);
        run.set(lease, nextLease);
        run.set(operation, '');
        run.set(axis, '');
        run.set(originX, x);
        run.set(originY, y);
        run.set(freeTime, false);
        run.emit(contactStarted, { pointerKind: kind, lease: nextLease, x, y });
      }
    );

    const sample = def.action('sample', (run, kind: string, crossedThreshold: boolean) => {
      if (!run.get(props.attached) || run.get(props.disabled)) return;
      const curPhase = run.get(phase);
      if (curPhase === 'idle' || run.get(pointerKind) !== kind) return;
      if (curPhase === 'pressed' && !crossedThreshold) return;
      if (curPhase !== 'dragging') {
        run.set(phase, 'dragging');
        run.emit(contactDragging, { pointerKind: kind, lease: run.get(lease) });
      }
    });

    const setIntent = def.action(
      'setIntent',
      (run, nextOp: string, nextAxis: string, nextFreeTime: boolean) => {
        run.set(operation, nextOp);
        run.set(axis, nextAxis);
        run.set(freeTime, nextFreeTime);
      }
    );

    const finish = def.action('finish', (run, kind: string) => {
      const curPhase = run.get(phase);
      if (curPhase === 'idle' || run.get(pointerKind) !== kind) return;
      const curLease = run.get(lease);
      run.set(phase, 'idle');
      run.set(pointerKind, '');
      run.set(lease, 0);
      run.set(operation, '');
      run.set(axis, '');
      run.set(freeTime, false);
      run.emit(contactFinished, { pointerKind: kind, lease: curLease });
    });

    const cancel = def.action('cancel', (run, reason: string) => {
      const wasActive = run.get(phase) !== 'idle';
      const curLease = run.get(lease);
      run.set(phase, 'idle');
      run.set(pointerKind, '');
      run.set(lease, 0);
      run.set(operation, '');
      run.set(axis, '');
      run.set(freeTime, false);
      if (wasActive) {
        run.emit(contactCanceled, { lease: curLease, reason });
      }
    });

    const emitCommand = def.action('emitCommand', (run, command: string) => {
      if (run.get(props.disabled)) return;
      run.emit(commandRequested, { command });
    });

    const setFocused = def.action('setFocused', (run, nextFocused: boolean) => {
      run.set(focused, nextFocused);
    });

    def.expose.action('begin', begin);
    def.expose.action('sample', sample);
    def.expose.action('setIntent', setIntent);
    def.expose.action('finish', finish);
    def.expose.action('cancel', cancel);
    def.expose.action('emitCommand', emitCommand);
    def.expose.action('setFocused', setFocused);

    return (renderer) => renderer.el('div', {}, [renderer.get(props.label)]);
  },
});
