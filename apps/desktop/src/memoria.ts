/**
 * Lo que la interfaz recuerda entre aperturas de la ventana: cerrar a la bandeja
 * destruye el WebView, así que sección de ajustes, filtros, pestañas y
 * desplazamientos se guardan aquí y se recuperan al volver.
 */
const KEY = 'nb.hub.vista.v1';
type Memoria = Record<string, string | number>;

function leerTodo(): Memoria {
  try {
    const valor: unknown = JSON.parse(localStorage.getItem(KEY) ?? '{}');
    return valor && typeof valor === 'object' && !Array.isArray(valor) ? (valor as Memoria) : {};
  } catch {
    return {};
  }
}
const memoria: Memoria = leerTodo();
let pendiente: ReturnType<typeof setTimeout> | undefined;

function escribir() {
  clearTimeout(pendiente);
  pendiente = setTimeout(() => {
    try {
      localStorage.setItem(KEY, JSON.stringify(memoria));
    } catch {
      /* Sin almacenamiento la interfaz sigue igual, solo no recuerda. */
    }
  }, 250);
}

/** Valor recordado si es uno de los admitidos; si no, el de partida. */
export function recordado<T extends string>(
  clave: string,
  admitidos: readonly T[],
  porDefecto: T
): T {
  const valor = memoria[clave];
  return admitidos.includes(valor as T) ? (valor as T) : porDefecto;
}

/** Guarda un valor para la próxima apertura. */
export function recordar(clave: string, valor: string) {
  if (memoria[clave] === valor) return;
  memoria[clave] = valor;
  escribir();
}

/**
 * Acción para un contenedor con desplazamiento propio: vuelve a la posición
 * guardada en cuanto el contenido alcanza esa altura y apunta cada cambio.
 */
export function desplazamiento(nodo: HTMLElement, clave: string) {
  let actual = clave;
  let restaurando = true;
  const restaurar = () => {
    const objetivo = Number(memoria[`scroll:${actual}`] ?? 0);
    restaurando = objetivo > 0;
    if (!restaurando) return;
    const inicio = performance.now();
    const intentar = () => {
      if (!restaurando) return;
      if (nodo.scrollHeight - nodo.clientHeight >= objetivo || performance.now() - inicio > 1500) {
        nodo.scrollTop = objetivo;
        restaurando = false;
      } else requestAnimationFrame(intentar);
    };
    requestAnimationFrame(intentar);
  };
  const alDesplazar = () => {
    if (restaurando) return;
    memoria[`scroll:${actual}`] = Math.round(nodo.scrollTop);
    escribir();
  };
  const alTocar = () => (restaurando = false);
  nodo.addEventListener('scroll', alDesplazar, { passive: true });
  nodo.addEventListener('wheel', alTocar, { passive: true });
  nodo.addEventListener('pointerdown', alTocar, { passive: true });
  nodo.addEventListener('keydown', alTocar);
  restaurar();
  return {
    update(nueva: string) {
      if (nueva === actual) return;
      actual = nueva;
      restaurar();
    },
    destroy() {
      nodo.removeEventListener('scroll', alDesplazar);
      nodo.removeEventListener('wheel', alTocar);
      nodo.removeEventListener('pointerdown', alTocar);
      nodo.removeEventListener('keydown', alTocar);
    }
  };
}
