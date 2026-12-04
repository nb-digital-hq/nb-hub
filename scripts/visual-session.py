#!/usr/bin/env python3
"""Ejecuta QA nativa sin usar la configuración personal de Hub."""

import ctypes
import json
import os
from pathlib import Path
import shutil
import signal
import subprocess
import sys
import time
import urllib.request

if sys.platform != "linux":
    raise SystemExit("Este arnés requiere Linux y WebKitGTK; no valida otros sistemas.")
if sys.argv[1:] not in [[], ["--restore"]]:
    raise SystemExit("Uso: visual-session.py [--restore]")

base = Path(__file__).resolve().parent.parent
os.chdir(base)
executable = base / "target/preview/nb-hub"
assert executable.is_file(), "Construye primero la vista previa"
profile = base / "target/f24-native-profile"
restore = "--restore" in sys.argv
if restore:
    assert profile.is_dir(), "Ejecuta primero el recorrido inicial"
else:
    profile.mkdir(mode=0o700)

# Adoptar descendientes propios mientras se retira el proceso bajo prueba.
ctypes.CDLL(None).prctl(36, 1, 0, 0, 0)
env = os.environ | {
    "XDG_CONFIG_HOME": str(profile / "config"),
    "XDG_DATA_HOME": str(profile / "data"),
    "XDG_CACHE_HOME": str(profile / "cache"),
    "WEBKIT_INSPECTOR_HTTP_SERVER": "127.0.0.1:9342",
    "NB_QA_INSPECTOR_PORT": "9342",
}
for name in ["APPIMAGE", "APPDIR"]:
    env.pop(name, None)

stage = "restore" if restore else "first"
result = None
with (base / f"target/f24-native-{stage}.log").open("w") as log:
    app = subprocess.Popen(
        [str(executable)], env=env, stdout=log,
        stderr=subprocess.STDOUT, start_new_session=True,
    )
    try:
        deadline = time.monotonic() + 20
        while True:
            try:
                urllib.request.urlopen("http://127.0.0.1:9342/", timeout=1).close()
                break
            except Exception:
                if time.monotonic() > deadline:
                    raise
                time.sleep(0.1)

        second = subprocess.run(
            [str(executable)], env=env, stdout=log,
            stderr=subprocess.STDOUT, timeout=15,
        )
        assert second.returncode == 0 and app.poll() is None
        (base / "target/f24-native-instance-proof.json").write_text(
            json.dumps({"secondExit": second.returncode, "firstStillRunning": True}) + "\n"
        )
        result = subprocess.run(
            ["node", "scripts/visual-qa.mjs"] + (["--restore"] if restore else []),
            env=env, timeout=240,
        )
        raise SystemExit(result.returncode)
    finally:
        try:
            os.killpg(app.pid, signal.SIGTERM)
        except ProcessLookupError:
            pass
        try:
            app.wait(timeout=10)
        except subprocess.TimeoutExpired:
            try:
                os.killpg(app.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            app.wait()
        if restore and result is not None and result.returncode == 0:
            shutil.rmtree(profile)
