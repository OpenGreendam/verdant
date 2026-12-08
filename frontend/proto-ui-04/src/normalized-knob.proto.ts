import { definePrototype } from '@proto.ui/core/authoring';

export default definePrototype({
  name: 'verdant-normalized-knob',
  setup(def) {
    const props = def.props.define({
      label: { type: 'string', default: '' },
      acceptedNorm: { type: 'number', default: 0 },
      defaultNorm: { type: 'number', default: 0 },
      stepNorm: { type: 'number', default: 0.01 },
      disabled: { type: 'boolean', default: false },
      basisKey: { type: 'string', default: '' },
    });

    const phase = def.state.define<string>('phase', { initialize: () => 'idle' });
    const liveNorm = def.state.define<number>('liveNorm', {
      initialize: (read) => read.get(props.acceptedNorm),
    });
    const initialNorm = def.state.define<number>('initialNorm', {
      initialize: (read) => read.get(props.acceptedNorm),
    });
    const inputKind = def.state.define<string>('inputKind', { initialize: () => '' });
    const focused = def.state.define<boolean>('focused', { initialize: () => false });

    const active = def.derive('active', (read) => read.get(phase) !== 'idle');
    const dragging = def.derive('dragging', (read) => read.get(phase) === 'dragging');
    const displayNorm = def.derive('displayNorm', (read) =>
      read.get(phase) === 'idle' ? read.get(props.acceptedNorm) : read.get(liveNorm)
    );

    def.expose.state('label', props.label);
    def.expose.state('acceptedNorm', props.acceptedNorm);
    def.expose.state('defaultNorm', props.defaultNorm);
    def.expose.state('stepNorm', props.stepNorm);
    def.expose.state('disabled', props.disabled);
    def.expose.state('basisKey', props.basisKey);
    def.expose.state('phase', phase);
    def.expose.state('liveNorm', liveNorm);
    def.expose.state('initialNorm', initialNorm);
    def.expose.state('inputKind', inputKind);
    def.expose.state('focused', focused);
    def.expose.state('active', active);
    def.expose.state('dragging', dragging);
    def.expose.state('displayNorm', displayNorm);

    const valuePreview = def.expose.event<{ normalized: number }>('valuePreview');
    const valueCommit = def.expose.event<{ normalized: number; origin: number; reset: boolean }>(
      'valueCommit'
    );
    const interactionCancel = def.expose.event<{ restore: number; reason: string }>(
      'interactionCancel'
    );
    const exactEntryRequested = def.expose.event<{ label: string }>('exactEntryRequested');

    const begin = def.action('begin', (run, input: string, reset: boolean) => {
      if (run.get(props.disabled)) return;
      const accepted = run.get(props.acceptedNorm);
      if (reset) {
        const defVal = run.get(props.defaultNorm);
        run.set(phase, 'idle');
        run.set(inputKind, '');
        run.set(liveNorm, accepted);
        run.emit(valueCommit, { normalized: defVal, origin: accepted, reset: true });
        return;
      }
      run.set(phase, 'armed');
      run.set(inputKind, input);
      run.set(initialNorm, accepted);
      run.set(liveNorm, accepted);
    });

    const preview = def.action('preview', (run, nextNorm: number, crossedThreshold: boolean) => {
      if (run.get(props.disabled)) return;
      const curPhase = run.get(phase);
      if (curPhase === 'idle') return;
      if (curPhase === 'armed' && !crossedThreshold) return;
      run.set(phase, 'dragging');
      run.set(liveNorm, nextNorm);
      run.emit(valuePreview, { normalized: nextNorm });
    });

    const finish = def.action('finish', (run, finalNorm: number, shouldCommit: boolean) => {
      const curPhase = run.get(phase);
      const accepted = run.get(props.acceptedNorm);
      const origin = run.get(initialNorm);
      run.set(phase, 'idle');
      run.set(inputKind, '');
      run.set(liveNorm, accepted);
      if (curPhase === 'idle') return;
      if (shouldCommit && curPhase === 'dragging') {
        run.emit(valueCommit, { normalized: finalNorm, origin, reset: false });
      } else {
        run.emit(interactionCancel, { restore: accepted, reason: 'release-without-drag' });
      }
    });

    const commitDirect = def.action('commitDirect', (run, nextNorm: number, reset: boolean) => {
      if (run.get(props.disabled)) return;
      const accepted = run.get(props.acceptedNorm);
      run.set(phase, 'idle');
      run.set(inputKind, '');
      run.set(liveNorm, accepted);
      run.emit(valueCommit, { normalized: nextNorm, origin: accepted, reset });
    });

    const cancel = def.action('cancel', (run, reason: string) => {
      const wasActive = run.get(phase) !== 'idle';
      const accepted = run.get(props.acceptedNorm);
      run.set(phase, 'idle');
      run.set(inputKind, '');
      run.set(liveNorm, accepted);
      if (wasActive) {
        run.emit(interactionCancel, { restore: accepted, reason });
      }
    });

    const syncIdle = def.action('syncIdle', (run, accepted: number) => {
      if (run.get(phase) === 'idle') {
        run.set(liveNorm, accepted);
        run.set(initialNorm, accepted);
      }
    });

    const requestExactEntry = def.action('requestExactEntry', (run) => {
      if (run.get(props.disabled)) return;
      run.emit(exactEntryRequested, { label: run.get(props.label) });
    });

    const setFocused = def.action('setFocused', (run, nextFocused: boolean) => {
      run.set(focused, nextFocused);
    });

    def.expose.action('begin', begin);
    def.expose.action('preview', preview);
    def.expose.action('finish', finish);
    def.expose.action('commitDirect', commitDirect);
    def.expose.action('cancel', cancel);
    def.expose.action('syncIdle', syncIdle);
    def.expose.action('requestExactEntry', requestExactEntry);
    def.expose.action('setFocused', setFocused);

    return (renderer) => renderer.el('div', {}, [renderer.get(props.label)]);
  },
});
