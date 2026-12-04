import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { render } from 'svelte/server';
import Avisos from './Avisos.svelte';
import { notificar, notificaciones } from './notificaciones.svelte';
import { DURACION, VISIBLES } from './notificaciones';

beforeEach(() => vi.useFakeTimers({ toFake: ['setInterval', 'clearInterval', 'performance'] }));
afterEach(() => {
  notificaciones.vaciar();
  vi.useRealTimers();
});
describe('cola de notificaciones', () => {
  it('deduplica mensaje, clase y detalle y renueva su caducidad', () => {
    notificar.exito('Guardado');
    vi.advanceTimersByTime(3000);
    notificar.exito('Guardado');
    expect(notificaciones.lista).toMatchObject([{ veces: 2 }]);
    vi.advanceTimersByTime(3000);
    expect(notificaciones.lista).toHaveLength(1);
    vi.advanceTimersByTime(1000);
    expect(notificaciones.lista).toHaveLength(0);
    notificar.error('Fallo', 'A');
    notificar.error('Fallo', 'B');
    expect(notificaciones.lista).toHaveLength(2);
  });
  it('limita la cola, permite cierre y libera el único reloj al vaciarse', () => {
    for (let i = 0; i < 5; i++) notificar.informacion(String(i));
    expect(notificaciones.lista).toHaveLength(VISIBLES);
    expect(notificaciones.lista[0].mensaje).toBe('2');
    for (const aviso of [...notificaciones.lista]) notificaciones.cerrar(aviso.id);
    expect(vi.getTimerCount()).toBe(0);
  });
  it('mantiene pausas independientes para puntero y foco, incluso si coinciden', () => {
    notificar.exito('Guardado');
    vi.advanceTimersByTime(1000);
    notificaciones.pausar(true, 'puntero');
    notificaciones.pausar(true, 'foco');
    vi.advanceTimersByTime(10000);
    notificaciones.pausar(false, 'puntero');
    vi.advanceTimersByTime(10000);
    expect(notificaciones.lista).toHaveLength(1);
    notificaciones.pausar(false, 'foco');
    vi.advanceTimersByTime(2999);
    expect(notificaciones.lista).toHaveLength(1);
    vi.advanceTimersByTime(251);
    expect(notificaciones.lista).toHaveLength(0);
  });
  it('da más tiempo a errores y vaciar elimina las pausas anteriores', () => {
    notificar.error('Fallo');
    vi.advanceTimersByTime(DURACION.error! - 250);
    expect(notificaciones.lista).toHaveLength(1);
    vi.advanceTimersByTime(250);
    expect(notificaciones.lista).toHaveLength(0);
    notificaciones.pausar(true);
    notificaciones.vaciar();
    notificar.exito('Listo');
    vi.advanceTimersByTime(DURACION.exito!);
    expect(notificaciones.lista).toHaveLength(0);
  });
  it('presenta regiones separadas y detalle seleccionable con cierre traducido', () => {
    notificar.exito('Listo');
    notificar.error('Fallo', 'CODIGO_SEGURO');
    const html = render(Avisos, { props: { locale: 'en' } }).body;
    expect(html).toContain('role="status"');
    expect(html).toContain('aria-live="polite"');
    expect(html).toContain('role="log"');
    expect(html).toContain('aria-live="assertive"');
    expect(html).toContain('Dismiss notification');
    expect(html).toContain('CODIGO_SEGURO');
    expect(html).toContain('data-menu-nativo="true"');
  });
});
