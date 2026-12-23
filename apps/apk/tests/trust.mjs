// Checks on an emulator that the app accepts a self-signed certificate only after the person
// trusted exactly that one (apps/apk/README.md).
//
// Usage: node apps/apk/tests/trust.mjs <debug.apk> [folder for the screenshot of a failure]

import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { X509Certificate } from "node:crypto";
import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { createServer } from "node:https";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fill, install, log, press, screenshot, see, start } from "./phone.mjs";

const [apk, results = tmpdir()] = process.argv.slice(2);
const folder = mkdtempSync(join(tmpdir(), "inkspace-trust-"));

/** The address of this machine inside an emulator. */
const HOST = "10.0.2.2";
const SERVER = `${HOST}:8443`;
const API = `${HOST}:9443`;

function certificate(name) {
  const [key, cert] = [join(folder, `${name}.key`), join(folder, `${name}.crt`)];
  execFileSync(
    "openssl",
    [
      ...["req", "-x509", "-newkey", "ec", "-pkeyopt", "ec_paramgen_curve:prime256v1", "-nodes"],
      ...["-days", "30", "-subj", `/CN=${name}`, "-addext", `subjectAltName=IP:${HOST}`],
      ...["-keyout", key, "-out", cert],
    ],
    { stdio: "ignore" }
  );
  const pem = readFileSync(cert);
  const { fingerprint256 } = new X509Certificate(pem);
  return { key: readFileSync(key), cert: pem, start: fingerprint256.slice(0, 23) };
}

const PAGE = `<!doctype html>
<meta name="application-name" content="Inkspace" />
<h1>The Web App</h1>
<p></p>
<script>
  const say = (text) => { document.querySelector("p").textContent = text; };
  fetch("https://${API}/").then((answer) => answer.text()).then(say, () => say("No API"));
</script>`;

/** Counts the requests, because a refused certificate has to end the connection before the first. */
function serve(port, identity, type, body) {
  const server = createServer(identity, (_, response) => {
    server.count += 1;
    response.writeHead(200, {
      "content-type": type,
      "access-control-allow-origin": "*",
      connection: "close",
    });
    response.end(body);
  });
  server.count = 0;
  return server.listen(port);
}

const [first, second, api] = ["first", "second", "api"].map(certificate);
const servers = {
  web: serve(8443, first, "text/html", PAGE),
  api: serve(9443, api, "text/plain", "The API answers"),
};

const steps = {
  async "asks before it trusts, and cancelling leaves the server alone"() {
    start();
    await fill("Server Address", SERVER);
    await press("Continue");
    await see("Trust This Certificate?");
    await see(first.start);
    await press("Cancel");
    await see("Sign In to Your Server");
    assert.equal(servers.web.count, 0);
  },
  async "opens the web app once the certificate is trusted"() {
    await press("Continue");
    await see(first.start);
    await press("Trust");
    await see(`also uses the address ${API}`);
    await see(api.start);
    assert.equal(servers.api.count, 0);
    await press("Trust");
    await see("The API answers");
  },
  async "asks nothing after a restart"() {
    start();
    await see("The API answers");
  },
  async "warns about another certificate at the same address"() {
    const { count } = servers.web;
    servers.web.setSecureContext(second);
    start();
    await see("This is not the certificate you trusted before.");
    await see(second.start);
    await press("Cancel");
    await see("Sign In to Your Server");
    assert.equal(servers.web.count, count);
  },
};

try {
  install(apk);
  for (const [name, run] of Object.entries(steps)) {
    await run();
    process.stdout.write(`✔ ${name}\n`);
  }
} catch (error) {
  writeFileSync(join(results, "failure.png"), screenshot());
  writeFileSync(join(results, "logcat.txt"), log());
  throw error;
} finally {
  for (const server of Object.values(servers)) {
    server.close();
    server.closeAllConnections();
  }
}
