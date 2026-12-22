// Runs the editor for one document that the Inkspace page hands over, and hands the changed
// document back. The editor believes that it talks to a document server. This file answers instead
// of one, so a document never leaves the browser (docs/adr/010-browser-editor.md).

(() => {
  /** Where the files of the editor are. The version is the one in `BrowserEditorConfig`. */
  const FILES = `${location.origin}/{{version}}`;
  const EDITORS = { document: "word", spreadsheet: "cell", presentation: "slide" };
  /** The only participant, as the editor names one: the id of the person and a number. */
  const PERSON = "1";
  const PARTICIPANT = "11";
  /** What the converter calls them. It has to be told for CSV files. */
  const UTF_8 = 46;
  const COMMA = 4;
  const SHEETS = 8194;
  const IMAGE_ENDINGS = { "image/jpeg": "jpg", "image/png": "png" };

  const CSV = `<m_nFormatTo>${SHEETS}</m_nFormatTo>
  <m_nCsvTxtEncoding>${UTF_8}</m_nCsvTxtEncoding>
  <m_nCsvDelimiter>${COMMA}</m_nCsvDelimiter>`;

  /** Pictures of the document by name. */
  const pictures = new Map();
  let port;
  let editor;
  let extension;
  let converter;
  let changes = 0;

  window.APP = {};

  function loadScript(source) {
    return new Promise((resolve, reject) => {
      const script = document.createElement("script");
      script.src = source;
      script.onload = resolve;
      script.onerror = () => reject(new Error(`${source} did not load`));
      document.head.append(script);
    });
  }

  /** The converter between office files and the format that the editor works on. */
  async function startConverter() {
    const ready = new Promise((resolve) => {
      window.Module = { onRuntimeInitialized: resolve, print() {}, printErr() {} };
    });
    await loadScript(`${FILES}/x2t/x2t.js`);
    await ready;
    const { Module } = window;
    for (const folder of ["", "/media", "/fonts", "/themes"]) {
      Module.FS.mkdir(`/working${folder}`);
    }
    for (const [name, { bytes }] of pictures) {
      Module.FS.writeFile(`/working/media/${name}`, bytes);
    }
    return Module;
  }

  async function convert(bytes, from, to) {
    converter ??= startConverter();
    const module = await converter;
    const source = `/working/source.${from}`;
    const target = `/working/target.${to}`;
    const task = `<?xml version="1.0" encoding="utf-8"?>
<TaskQueueDataConvert>
  <m_sFileFrom>${source}</m_sFileFrom>
  <m_sThemeDir>/working/themes</m_sThemeDir>
  <m_sFileTo>${target}</m_sFileTo>
  <m_bIsNoBase64>false</m_bIsNoBase64>
  ${from === "csv" ? CSV : ""}
</TaskQueueDataConvert>`;
    try {
      module.FS.writeFile(source, bytes);
      module.FS.writeFile("/working/task.xml", task);
      const code = module.ccall("main1", "number", ["string"], ["/working/task.xml"]);
      if (code !== 0) {
        throw new Error(`The converter answered ${code}`);
      }
      const result = module.FS.readFile(target);
      module.FS.unlink(source);
      module.FS.unlink(target);
      return result;
    } catch (error) {
      // After a crash its memory cannot be trusted.
      converter = undefined;
      throw error;
    }
  }

  function keepPicture(name, bytes) {
    const url = URL.createObjectURL(new Blob([bytes]));
    pictures.set(name, { bytes, url });
    return url;
  }

  async function readPictures() {
    const { FS } = await converter;
    for (const name of FS.readdir("/working/media")) {
      if (name !== "." && name !== "..") {
        keepPicture(name, FS.readFile(`/working/media/${name}`));
      }
    }
  }

  /** Takes in a picture that the person adds. */
  async function addPicture(file) {
    const ending = IMAGE_ENDINGS[file.type];
    if (!ending) {
      return undefined;
    }
    const bytes = new Uint8Array(await file.arrayBuffer());
    const name = `added-${Date.now()}-${pictures.size}.${ending}`;
    const { FS } = await converter;
    FS.writeFile(`/working/media/${name}`, bytes);
    const url = keepPicture(name, bytes);
    editorWindow().AscCommon.g_oDocumentUrls.addImageUrl(name, url);
    return { name, url };
  }

  window.APP.UploadImageFiles = async (files, _document, _user, _token, callback) => {
    const added = await Promise.all(Array.from(files, addPicture));
    callback(
      null,
      added.filter(Boolean).map(({ url }) => url)
    );
  };

  window.APP.AddImage = (onAdded) => {
    const input = document.createElement("input");
    input.type = "file";
    input.accept = Object.keys(IMAGE_ENDINGS).join(",");
    input.onchange = async () => {
      const added = input.files[0] && (await addPicture(input.files[0]));
      if (added) {
        onAdded(added);
      }
    };
    input.click();
  };

  function editorWindow() {
    return editor.getIframe().contentWindow;
  }

  const answers = {
    isSaveLock: () => ({ type: "saveLock", saveLock: false }),
    getMessages: () => ({ type: "message" }),
    getLock({ block = [] }) {
      const locks = block.map((item) => ({ time: Date.now(), user: PARTICIPANT, block: item }));
      const name = (item, index) => (typeof item === "string" ? item : (item.guid ?? index));
      const byName = () =>
        Object.fromEntries(block.map((item, index) => [name(item, index), locks[index]]));
      return { type: "getLock", locks: editor.kind === "document" ? byName() : locks };
    },
    saveChanges({ endSaveChanges }) {
      port.postMessage({ type: "changed" });
      if (endSaveChanges === false) {
        return { type: "savePartChanges", changesIndex: -1, time: -1 };
      }
      changes += 1;
      return { type: "unSaveLock", index: changes, time: Date.now() };
    },
    unLockDocument: ({ isSave }) => isSave && { type: "unSaveLock", time: -1, index: -1 },
    openDocument({ message }) {
      if (message?.c !== "imgurls") {
        return undefined;
      }
      const urls = (message.data ?? [])
        .filter((path) => pictures.has(path))
        .map((path) => ({ path, url: pictures.get(path).url }));
      const data = { type: "imgurls", status: "ok", data: { urls, error: 0 } };
      return { type: "documentOpen", data };
    },
  };

  function answer(message) {
    const reply = answers[message.type]?.(message);
    if (reply) {
      editor.sendMessageToOO(reply);
    }
  }

  function showEditor({ name, kind, canEdit, isDark, person }, content) {
    const events = {
      onDocumentReady: () => port.postMessage({ type: "opened" }),
      onError: ({ data }) => fail(data?.errorDescription ?? "unknown"),
    };
    editor = new window.DocsAPI.DocEditor("editor", {
      width: "100%",
      height: "100%",
      type: "desktop",
      document: {
        fileType: extension,
        // The editor caches nothing without a server, but it insists on a key.
        key: "document",
        title: name,
        url: URL.createObjectURL(new Blob([content])),
        permissions: { edit: canEdit, download: false, print: false },
      },
      documentType: EDITORS[kind],
      editorConfig: {
        mode: canEdit ? "edit" : "view",
        lang: "en",
        user: { id: PERSON, name: person },
        customization: {
          chat: false,
          compactHeader: true,
          features: { featuresTips: false },
          uiTheme: isDark ? "theme-dark" : "theme-light",
        },
      },
      events,
    });
    editor.kind = kind;
    editor.connectMockServer({
      getParticipants: () => ({
        index: 1,
        list: [
          {
            id: PARTICIPANT,
            idOriginal: PERSON,
            username: person,
            indexUser: 1,
            connectionId: PARTICIPANT,
            isCloseCoAuthoring: false,
            view: !canEdit,
          },
        ],
      }),
      getInitialChanges: () => [],
      getImageURL: async (path) => pictures.get(path)?.url ?? "",
      onAuth() {},
      onMessage: answer,
    });
  }

  async function open(document) {
    extension = document.extension;
    const content = await convert(new Uint8Array(document.content), extension, "bin");
    await readPictures();
    await loadScript(`${FILES}/office/web-apps/apps/api/documents/api.js`);
    showEditor(document, content);
  }

  /** The document as a file. It has to open again before it may replace anything. */
  async function save() {
    const target = editorWindow();
    const native = (target.editor ?? target.Asc.editor).asc_nativeGetFile();
    const bytes = typeof native === "string" ? new TextEncoder().encode(native) : native;
    const content = await convert(bytes, "bin", extension);
    await convert(content, extension, "bin");
    return content.slice().buffer;
  }

  function fail(reason) {
    port.postMessage({ type: "failed", reason: String(reason) });
  }

  async function onRequest({ data }) {
    if (data.type === "open") {
      await open(data).catch(fail);
      return;
    }
    try {
      const content = await save();
      port.postMessage({ type: "saved", id: data.id, content }, [content]);
    } catch (error) {
      port.postMessage({ type: "unsaved", id: data.id, reason: String(error) });
    }
  }

  /** Tells the Inkspace page that this one still runs, also while a conversion blocks it. */
  function startPulse(pulse) {
    const source =
      "onmessage = ({ ports: [port] }) => (port.onmessage = () => port.postMessage(null))";
    new Worker(URL.createObjectURL(new Blob([source]))).postMessage(null, [pulse]);
  }

  // Only the Inkspace page can have this one in a frame (`frame-ancestors`).
  window.addEventListener("message", (event) => {
    if (event.source === window.parent && event.ports[0] && !port) {
      let pulse;
      [port, pulse] = event.ports;
      startPulse(pulse);
      port.onmessage = onRequest;
    }
  });
  window.parent.postMessage("inkspace-editor-ready", "*");
})();
