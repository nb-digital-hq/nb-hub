/** Estado reactivo único de los avisos; el reloj se detiene durante la lectura. */
import {
  caducar,
  descartar,
  encolar,
  posponer,
  type Notificacion,
  type PeticionDeAviso
} from './notificaciones';

let cola = $state<Notificacion[]>([]);
let siguienteId = 1;
const pausas = new Set<string>();
let repaso: ReturnType<typeof setInterval> | null = null;
let ultimoRepaso = 0;
const ahora = () => performance.now();

function detenerSiVacia() {
  if (cola.length === 0 && repaso !== null) {
    clearInterval(repaso);
    repaso = null;
  }
}
function avanzar() {
  const tiempo = ahora();
  const delta = Math.max(0, tiempo - ultimoRepaso);
  cola = pausas.size ? posponer(cola, delta) : caducar(cola, tiempo);
  ultimoRepaso = tiempo;
  detenerSiVacia();
}
function anunciar(peticion: PeticionDeAviso) {
  if (repaso !== null) avanzar();
  cola = encolar(cola, peticion, ahora(), siguienteId++);
  if (repaso === null) {
    ultimoRepaso = ahora();
    repaso = setInterval(avanzar, 250);
  }
}

/** Recibe exclusivamente mensajes traducidos y detalles seguros, sin errores crudos. */
export const notificar = {
  exito(mensaje: string, detalle?: string) {
    anunciar({ clase: 'exito', mensaje, detalle });
  },
  informacion(mensaje: string, detalle?: string) {
    anunciar({ clase: 'informacion', mensaje, detalle });
  },
  error(mensaje: string, detalle?: string) {
    anunciar({ clase: 'error', mensaje, detalle });
  }
};

/** Cola y controles de presentación; puntero y foco conservan pausas independientes. */
export const notificaciones = {
  get lista(): readonly Notificacion[] {
    return cola;
  },
  cerrar(id: number) {
    cola = descartar(cola, id);
    detenerSiVacia();
  },
  pausar(detenida: boolean, motivo = 'lectura') {
    if (repaso !== null) avanzar();
    if (detenida) pausas.add(motivo);
    else pausas.delete(motivo);
  },
  vaciar() {
    cola = [];
    pausas.clear();
    detenerSiVacia();
  }
};
