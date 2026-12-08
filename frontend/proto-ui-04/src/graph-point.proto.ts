import { definePrototype } from '@proto.ui/core/authoring';

export default definePrototype({
  name: 'verdant-graph-point',
  setup(def) {
    const props = def.props.define({
      label: { type: 'string', default: '' },
      x: { type: 'number', default: 0.5 },
      y: { type: 'number', default: 0.5 },
      hasX: { type: 'boolean', default: true },
      hasY: { type: 'boolean', default: true },
      disabled: { type: 'boolean', default: false },
      authority: { type: 'string', default: '' },
    });

    const phase = def.state.define<string>('phase', { initialize: () => 'idle' });
    const previewX = def.state.define<number>('previewX', { initialize: (read) => read.get(props.x) });
    const previewY = def.state.define<number>('previewY', { initialize: (read) => read.get(props.y) });
    const axis = def.state.define<string>('axis', {
      initialize: (read) => (read.get(props.hasY) ? 'y' : 'x'),
    });
    const focused = def.state.define<boolean>('focused', { initialize: () => false });

    const active = def.derive('active', (read) => read.get(phase) !== 'idle');
    const activeValue = def.derive('activeValue', (read) =>
      read.get(axis) === 'x' ? read.get(previewX) : read.get(previewY)
    );

    def.expose.state('label', props.label);
    def.expose.state('x', props.x);
    def.expose.state('y', props.y);
    def.expose.state('hasX', props.hasX);
    def.expose.state('hasY', props.hasY);
    def.expose.state('disabled', props.disabled);
    def.expose.state('authority', props.authority);
    def.expose.state('phase', phase);
    def.expose.state('previewX', previewX);
    def.expose.state('previewY', previewY);
    def.expose.state('axis', axis);
    def.expose.state('focused', focused);
    def.expose.state('active', active);
    def.expose.state('activeValue', activeValue);

    const selected = def.expose.event<{ authority: string }>('selected');
    const valuePreview = def.expose.event<{ x: number; y: number; authority: string }>('valuePreview');
    const valueCommit = def.expose.event<{
      x: number;
      y: number;
      reset: boolean;
      authority: string;
    }>('valueCommit');
    const interactionCancel = def.expose.event<{ authority: string; reason: string }>(
      'interactionCancel'
    );
    const contextMenu = def.expose.event<{ authority: string }>('contextMenu');
    const exactEntry = def.expose.event<{ axis: string; authority: string }>('exactEntry');

    const begin = def.action('begin', (run, reset: boolean) => {
      if (run.get(props.disabled)) return;
      const auth = run.get(props.authority);
      if (!reset) {
        run.set(phase, 'pressed');
      }
      run.emit(selected, { authority: auth });
      if (reset) {
        const bx = run.get(props.x);
        const by = run.get(props.y);
        run.set(phase, 'idle');
        run.set(previewX, bx);
        run.set(previewY, by);
        run.emit(valueCommit, { x: bx, y: by, reset: true, authority: auth });
      }
    });

    const preview = def.action(
      'preview',
      (run, nextX: number, nextY: number, crossedThreshold: boolean) => {
        if (run.get(props.disabled)) return;
        const curPhase = run.get(phase);
        if (curPhase === 'idle') return;
        if (curPhase === 'pressed' && !crossedThreshold) return;
        run.set(phase, 'dragging');
        run.set(previewX, nextX);
        run.set(previewY, nextY);
        run.emit(valuePreview, { x: nextX, y: nextY, authority: run.get(props.authority) });
      }
    );

    const propose = def.action('propose', (run, nextX: number, nextY: number, reset: boolean) => {
      if (run.get(props.disabled)) return;
      run.set(phase, 'idle');
      run.set(previewX, run.get(props.x));
      run.set(previewY, run.get(props.y));
      run.emit(valueCommit, { x: nextX, y: nextY, reset, authority: run.get(props.authority) });
    });

    const cancel = def.action('cancel', (run, reason: string) => {
      const wasActive = run.get(phase) !== 'idle';
      run.set(phase, 'idle');
      run.set(previewX, run.get(props.x));
      run.set(previewY, run.get(props.y));
      if (wasActive) {
        run.emit(interactionCancel, { authority: run.get(props.authority), reason });
      }
    });

    const switchAxis = def.action('switchAxis', (run) => {
      if (run.get(props.disabled) || !run.get(props.hasX) || !run.get(props.hasY)) return;
      run.set(axis, run.get(axis) === 'x' ? 'y' : 'x');
    });

    const setAxis = def.action('setAxis', (run, nextAxis: string) => {
      if (run.get(props.disabled)) return;
      if (nextAxis === 'x' && !run.get(props.hasX)) return;
      if (nextAxis === 'y' && !run.get(props.hasY)) return;
      run.set(axis, nextAxis);
    });

    const syncIdle = def.action('syncIdle', (run, bx: number, by: number) => {
      if (run.get(phase) === 'idle') {
        run.set(previewX, bx);
        run.set(previewY, by);
      }
    });

    const requestContextMenu = def.action('requestContextMenu', (run) => {
      if (run.get(props.disabled)) return;
      run.emit(contextMenu, { authority: run.get(props.authority) });
    });

    const requestExactEntry = def.action('requestExactEntry', (run) => {
      if (run.get(props.disabled)) return;
      run.emit(exactEntry, { axis: run.get(axis), authority: run.get(props.authority) });
    });

    const setFocused = def.action('setFocused', (run, nextFocused: boolean) => {
      run.set(focused, nextFocused);
    });

    def.expose.action('begin', begin);
    def.expose.action('preview', preview);
    def.expose.action('propose', propose);
    def.expose.action('cancel', cancel);
    def.expose.action('switchAxis', switchAxis);
    def.expose.action('setAxis', setAxis);
    def.expose.action('syncIdle', syncIdle);
    def.expose.action('requestContextMenu', requestContextMenu);
    def.expose.action('requestExactEntry', requestExactEntry);
    def.expose.action('setFocused', setFocused);

    return (renderer) => renderer.el('div', {}, [renderer.get(props.label)]);
  },
});
