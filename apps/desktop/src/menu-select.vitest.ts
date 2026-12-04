import { it, expect } from 'vitest';
import { render } from 'svelte/server';
import MenuSelect from './MenuSelect.svelte';

it('el selector conserva su opción y expone el contrato accesible de teclado', () => {
  const html = render(MenuSelect, {
    props: {
      label: 'Application layout',
      value: 'list',
      options: [
        { value: 'list', label: 'List' },
        { value: 'grid', label: 'Grid' }
      ],
      onchange: () => {}
    }
  }).body;
  expect(html).toContain('role="combobox"');
  expect(html).toContain('aria-haspopup="listbox"');
  expect(html).toContain('aria-expanded="false"');
  expect(html).toContain('aria-label="Application layout"');
  expect(html).toContain('List');
});
it('sin opción elegida utiliza el rótulo proporcionado sin introducir español', () => {
  const html = render(MenuSelect, {
    props: { label: 'Choose layout', value: 'absent', options: [], onchange: () => {} }
  }).body;
  expect(html).toContain('Choose layout');
  expect(html).not.toContain('Seleccionar');
});
