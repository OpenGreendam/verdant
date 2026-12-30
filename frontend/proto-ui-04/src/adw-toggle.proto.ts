import { definePrototype } from '@proto.ui/core/authoring';
import { setupPressable } from './adw-pressable';

/** A control that stands for something that is on or off, or chosen among others. */
export default definePrototype({
  name: 'adw-toggle',
  setup: (def) => setupPressable(def, true),
});
