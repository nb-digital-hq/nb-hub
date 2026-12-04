/** Geometría en píxeles CSS del viewport del webview, incluido su zoom nativo. */
export function popupPosition(
  anchor: { left: number; right: number; top: number; bottom: number; width: number },
  naturalWidth: number,
  naturalHeight: number,
  viewportWidth: number,
  viewportHeight: number
) {
  const margin = 8,
    gap = 4;
  const width = Math.max(
    0,
    Math.min(Math.max(anchor.width, naturalWidth, 176), viewportWidth - margin * 2)
  );
  const below = Math.max(0, viewportHeight - margin - anchor.bottom - gap);
  const above = Math.max(0, anchor.top - margin - gap);
  const upwards = below < Math.min(naturalHeight, 320) && above > below;
  const height = Math.min(
    naturalHeight,
    320,
    Math.max(0, viewportHeight - margin * 2),
    upwards ? above : below
  );
  const left = Math.max(margin, Math.min(anchor.right - width, viewportWidth - margin - width));
  const top = Math.max(
    margin,
    Math.min(
      upwards ? anchor.top - gap - height : anchor.bottom + gap,
      viewportHeight - margin - height
    )
  );
  return { left, top, width, height };
}
