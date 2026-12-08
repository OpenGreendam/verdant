import { definePrototype, tw } from '@proto.ui/core/authoring';

function chipStyle(tone: string) {
  if (tone === 'success') return tw('verdant-runtime-chip verdant-runtime-chip-success');
  if (tone === 'warning') return tw('verdant-runtime-chip verdant-runtime-chip-warning');
  if (tone === 'error') return tw('verdant-runtime-chip verdant-runtime-chip-error');
  if (tone === 'info') return tw('verdant-runtime-chip verdant-runtime-chip-info');
  return tw('verdant-runtime-chip');
}

function dotStyle(tone: string) {
  if (tone === 'success') return tw('verdant-runtime-dot verdant-runtime-dot-success');
  if (tone === 'warning') return tw('verdant-runtime-dot verdant-runtime-dot-warning');
  if (tone === 'error') return tw('verdant-runtime-dot verdant-runtime-dot-error');
  if (tone === 'info') return tw('verdant-runtime-dot verdant-runtime-dot-info');
  return tw('verdant-runtime-dot');
}

export default definePrototype({
  name: 'verdant-runtime-status',
  setup(def) {
    const props = def.props.define({
      label: { type: 'string', default: '' },
      tone: { type: 'string', default: 'neutral' },
    });

    const chip = def.derive('chipStyle', (read) => chipStyle(read.get(props.tone)));
    const dot = def.derive('dotStyle', (read) => dotStyle(read.get(props.tone)));
    def.expose.state('label', props.label);
    def.expose.state('tone', props.tone);

    // Activating the chip asks the owner to reveal where render problems live.
    const openDockRequest = def.expose.event<{ open: boolean }>('openDockRequest');
    const openDock = def.action('openDock', (run) => {
      run.emit(openDockRequest, { open: true });
    });
    def.expose.action('openDock', openDock);
    def.event.on('press.commit', openDock);

    return (renderer) =>
      renderer.el('button', { style: renderer.get(chip) }, [
        renderer.el('i', { style: renderer.get(dot) }),
        renderer.get(props.label),
      ]);
  },
});
