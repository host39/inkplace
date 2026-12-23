// Drives the installed debug app on a device or an emulator, over the debugging port of its WebView.

import { execFileSync } from "node:child_process";
import { setTimeout as wait } from "node:timers/promises";

const APP = "com.host39.inkspace";
const PORT = 9333;

const adb = (...args) => execFileSync("adb", args, { encoding: "utf8" });

export const install = (apk) => {
  adb("install", "-r", apk);
  adb("shell", "pm", "clear", APP);
};

/** Starts the app from nothing, as after a restart of the phone. */
export const start = () => {
  adb("shell", "am", "force-stop", APP);
  adb("shell", "am", "start", "-W", "-n", `${APP}/.MainActivity`);
};

export const screenshot = () =>
  execFileSync("adb", ["exec-out", "screencap", "-p"], { maxBuffer: 64 * 1024 * 1024 });

/** What the app, its WebView and a crash wrote. */
export const log = () =>
  adb(
    ...[
      "logcat",
      "-d",
      "-b",
      "main,system,crash",
      "-s",
      "ActivityManager:I",
      "ActivityTaskManager:I",
    ],
    ...["AndroidRuntime", "DEBUG", "RustStdoutStderr", "Tauri", "chromium"]
  );

/** Runs an expression in the page that the app shows, or in one of its frames. */
export async function evaluate(expression, frame = "") {
  const process = adb("shell", "pidof", APP).trim();
  adb("forward", `tcp:${PORT}`, `localabstract:webview_devtools_remote_${process}`);
  const pages = await (await fetch(`http://127.0.0.1:${PORT}/json`)).json();
  const page = pages.find(({ type, url }) =>
    frame ? url.includes(frame) : type === "page" && url !== "about:blank"
  );
  const socket = new WebSocket(page.webSocketDebuggerUrl);
  try {
    return await new Promise((resolve, reject) => {
      socket.onerror = () => reject(new Error("The WebView closed the connection"));
      socket.onclose = socket.onerror;
      socket.onopen = () =>
        socket.send(
          JSON.stringify({
            id: 1,
            method: "Runtime.evaluate",
            params: { expression, returnByValue: true, awaitPromise: true },
          })
        );
      socket.onmessage = ({ data }) => {
        const { id, error, result: answer } = JSON.parse(data);
        if (id !== 1) {
          return;
        }
        // A page that goes away while it is asked answers with an error.
        if (error) {
          reject(new Error(error.message));
          return;
        }
        const { result, exceptionDetails } = answer;
        if (exceptionDetails) {
          reject(new Error(exceptionDetails.exception?.description ?? exceptionDetails.text));
        } else {
          resolve(result.value);
        }
      };
    });
  } finally {
    socket.onclose = null;
    socket.close();
  }
}

/** Waits until an expression is true in the page. A page that is still loading counts as no. */
export async function until(expression, seconds = 60, frame = "") {
  const end = Date.now() + seconds * 1000;
  let last;
  while (Date.now() < end) {
    try {
      last = await evaluate(expression, frame);
      if (last) {
        return last;
      }
    } catch (error) {
      last = error.message;
    }
    await wait(500);
  }
  throw new Error(`Waited ${seconds} s for ${expression}, last: ${last}`);
}

/** Waits for a text on the page. */
export const see = (text, seconds) =>
  until(`document.body.innerText.includes(${JSON.stringify(text)})`, seconds);

const button = (name) =>
  `[...document.querySelectorAll("button")].find((it) => it.innerText.trim() === ${JSON.stringify(name)})`;

export async function press(name) {
  await until(`!!${button(name)} && !${button(name)}.disabled`);
  await evaluate(`${button(name)}.click()`);
}

/** Types into the field with a label, the way React notices. */
export async function fill(label, value) {
  const field = `[...document.querySelectorAll("label")].find((it) => it.innerText.trim().startsWith(${JSON.stringify(label)}))?.control`;
  await until(`!!${field}`);
  await evaluate(`{
    const field = ${field};
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value").set.call(field, ${JSON.stringify(value)});
    field.dispatchEvent(new Event("input", { bubbles: true }));
  }`);
}
