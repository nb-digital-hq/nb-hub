// Cliente de QA del protocolo de inspección de WebKitGTK; nunca se incluye en producto.
export class WebKit {
  constructor(port, commandTimeout) {
    this.port = port;
    this.commandTimeout = commandTimeout;
    this.pending = new Map();
    this.sequence = 1;
  }
  static async connect(port = 9340, commandTimeout = 15000) {
    const client = new WebKit(port, commandTimeout);
    const deadline = Date.now() + 20000;
    let address;
    while (Date.now() < deadline) {
      try {
        const html = await (await fetch(`http://127.0.0.1:${port}/`)).text();
        address = html.match(/\/socket\/[^'"\s]+/)?.[0];
        if (address) break;
      } catch {}
      await new Promise((r) => setTimeout(r, 100));
    }
    if (!address) throw new Error('INSPECTOR_UNAVAILABLE');
    client.socket = new WebSocket(`ws://127.0.0.1:${port}${address}`);
    await new Promise((resolve, reject) => {
      const timer = setTimeout(() => reject(new Error('TARGET_TIMEOUT')), 10000);
      client.socket.onerror = () => reject(new Error('INSPECTOR_FAILED'));
      client.socket.onmessage = (event) => {
        const packet = JSON.parse(String(event.data));
        if (packet.method === 'Target.targetCreated') {
          client.target = packet.params.targetInfo.targetId;
          clearTimeout(timer);
          resolve();
        }
        if (packet.method === 'Target.dispatchMessageFromTarget')
          client.receive(JSON.parse(packet.params.message));
      };
    });
    await client.send('Runtime.enable');
    return client;
  }
  receive(packet) {
    const waiting = this.pending.get(packet.id);
    if (!waiting) return;
    this.pending.delete(packet.id);
    clearTimeout(waiting.timer);
    if (packet.error) waiting.reject(new Error(packet.error.message));
    else waiting.resolve(packet.result);
  }
  send(method, params = {}) {
    const id = this.sequence++;
    return new Promise((resolve, reject) => {
      const timer = setTimeout(() => {
        this.pending.delete(id);
        reject(new Error('INSPECTOR_COMMAND_TIMEOUT'));
      }, this.commandTimeout);
      this.pending.set(id, { resolve, reject, timer });
      this.socket.send(
        JSON.stringify({
          id: id + 100000,
          method: 'Target.sendMessageToTarget',
          params: { targetId: this.target, message: JSON.stringify({ id, method, params }) }
        })
      );
    });
  }
  async evaluate(expression) {
    let result = await this.send('Runtime.evaluate', { expression, returnByValue: false });
    if (result.wasThrown) throw new Error('PAGE_EVALUATION_FAILED');
    if (result.result?.className === 'Promise')
      result = await this.send('Runtime.awaitPromise', {
        promiseObjectId: result.result.objectId,
        returnByValue: true
      });
    if (result.wasThrown) throw new Error('PAGE_PROMISE_FAILED');
    if (result.result?.objectId && result.result?.className !== 'Promise')
      result = await this.send('Runtime.callFunctionOn', {
        objectId: result.result.objectId,
        functionDeclaration: 'function(){return this;}',
        returnByValue: true
      });
    return result.result?.value;
  }
  async until(expression, timeoutMs = 20000) {
    const deadline = Date.now() + timeoutMs;
    while (Date.now() < deadline) {
      try {
        if (await this.evaluate(expression)) return;
      } catch {}
      await new Promise((r) => setTimeout(r, 100));
    }
    throw new Error(`PAGE_ASSERTION_FAILED: ${expression}`);
  }
  async screenshot(path, scale = 1) {
    const { writeFile } = await import('node:fs/promises');
    const rect = await this.evaluate('({width:innerWidth,height:innerHeight})');
    // WebKit snapshotRect usa coordenadas sin el zoom nativo del webview.
    rect.width = Math.round(rect.width * scale);
    rect.height = Math.round(rect.height * scale);
    const image = await this.send('Page.snapshotRect', {
      x: 0,
      y: 0,
      ...rect,
      coordinateSystem: 'Viewport'
    });
    await writeFile(path, Buffer.from(image.dataURL.split(',')[1], 'base64'));
  }
  close() {
    this.socket.close();
    for (const job of this.pending.values()) {
      clearTimeout(job.timer);
      job.reject(new Error('INSPECTOR_CLOSED'));
    }
    this.pending.clear();
  }
}
