// El recorrido visual unifica la validación Material y la nueva carcasa persistente.
process.env.NB_QA_INSPECTOR_PORT ??= '9350';
await import('./visual-qa.mjs');
