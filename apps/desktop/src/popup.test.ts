import assert from 'node:assert/strict';
import test from 'node:test';
import { popupPosition } from './popup.ts';
test('popover cabe en esquinas, ventanas estrechas y zoom, volteando y limitando altura', () => {
  for (const [w, h] of [
    [1280, 960],
    [720, 600],
    [480, 400],
    [200, 120]
  ])
    for (const x of [8, w / 2, w - 100])
      for (const y of [8, h / 2, h - 40]) {
        const r = popupPosition(
          { left: x, right: x + 90, width: 90, top: y, bottom: y + 32 },
          600,
          1000,
          w,
          h
        );
        assert.ok(
          r.left >= 8 && r.top >= 8 && r.left + r.width <= w - 8 && r.top + r.height <= h - 8
        );
        assert.ok(r.height <= 320 && r.height >= 0);
      }
  const r = popupPosition(
    { left: 500, right: 620, width: 120, top: 550, bottom: 590 },
    230,
    500,
    720,
    600
  );
  assert.ok(r.top + r.height < 550);
});
