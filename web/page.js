import { examples } from "./examples.js";
import { colorErrors, colorScript } from "./colors.js";

const $ = (id) => document.getElementById(id);
const SCRIPT = "main.qtl";
/** @type {Map<string, string>} the script and the data files, by name */
let files = new Map();
let open = SCRIPT;
let worker, running = null, runs = 0;

function paint() {
  const text = $("text").value;
  // The extra line keeps both layers the same height when the text ends in one.
  $("paint").replaceChildren(...(open === SCRIPT ? colorScript(text) : [text]), "\n");
  follow();
}

function follow() {
  $("paint").scrollTop = $("text").scrollTop;
  $("paint").scrollLeft = $("text").scrollLeft;
}

function show(name) {
  open = name;
  $("tabs").replaceChildren(...[...files.keys()].map((file) => {
    const tab = document.createElement("button");
    tab.role = "tab";
    tab.textContent = file;
    tab.ariaSelected = String(file === name);
    tab.onclick = () => show(file);
    return tab;
  }));
  $("text").value = files.get(name);
  $("text").scrollTop = $("text").scrollLeft = 0;
  paint();
}

function start(script, data) {
  files = new Map([[SCRIPT, script], ...Object.entries(data)]);
  show(SCRIPT);
  run(false);
}

function newWorker() {
  worker = new Worker("worker.js");
  worker.onmessage = ({ data }) => {
    if (data.id !== running) return;
    done();
    print(data.output || "(the script printed nothing)");
    $("saved").replaceChildren(...data.saved.map(([name, content]) => {
      const button = document.createElement("button");
      button.textContent = `Download ${name}`;
      button.onclick = () => download(name, content);
      return button;
    }));
  };
}

function done() {
  running = null;
  $("run").textContent = "Run";
  $("test").disabled = $("inspect").disabled = false;
}

/** @param {boolean} tests @param {string} [inspect] a data file to report on instead */
function run(tests, inspect) {
  if (running !== null) {
    worker.terminate();
    newWorker();
    done();
    print("stopped");
    return;
  }
  running = ++runs;
  $("run").textContent = "Stop";
  $("test").disabled = $("inspect").disabled = true;
  $("saved").replaceChildren();
  const data = [...files].filter(([name]) => name !== SCRIPT);
  worker.postMessage({ id: running, script: files.get(SCRIPT), files: data, tests, inspect, trace: $("trace").checked });
}

function print(text) {
  $("output").replaceChildren(...colorErrors(text));
}

function download(name, content) {
  const link = document.createElement("a");
  link.href = URL.createObjectURL(new Blob([content], { type: name.endsWith(".svg") ? "image/svg+xml" : "text/csv" }));
  link.download = name;
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), 1000);
}

// A link holds the script and its files after the #, which browsers do not
// send to the server.
async function pack(value) {
  const stream = new Blob([JSON.stringify(value)]).stream().pipeThrough(new CompressionStream("deflate-raw"));
  const bytes = new Uint8Array(await new Response(stream).arrayBuffer());
  let text = "";
  for (const b of bytes) text += String.fromCharCode(b);
  return btoa(text).replaceAll("+", "-").replaceAll("/", "_").replaceAll("=", "");
}

async function unpack(text) {
  const bytes = Uint8Array.from(atob(text.replaceAll("-", "+").replaceAll("_", "/")), (c) => c.charCodeAt(0));
  const stream = new Blob([bytes]).stream().pipeThrough(new DecompressionStream("deflate-raw"));
  return JSON.parse(await new Response(stream).text());
}

$("text").oninput = () => {
  files.set(open, $("text").value);
  paint();
};
$("text").onscroll = follow;
$("run").onclick = () => run(false);
$("test").onclick = () => run(true);
$("inspect").onclick = () => {
  const file = open === SCRIPT ? [...files.keys()].find((name) => name !== SCRIPT) : open;
  if (file) run(false, file);
  else print("Add a CSV file first, with “Add file”.");
};
document.addEventListener("keydown", (e) => {
  if (e.key === "Enter" && (e.ctrlKey || e.metaKey) && running === null) {
    e.preventDefault();
    run(false);
  }
});
$("file").onchange = async ({ target }) => {
  let last;
  for (const file of target.files) {
    if (file.size > 20_000_000) {
      print(`error: ${file.name} is too large for this page; the limit is 20 MB\n = help: install Quartile to work with large files\n`);
      continue;
    }
    files.set(file.name, await file.text());
    last = file.name;
  }
  target.value = "";
  if (last) show(last);
};
$("share").onclick = async () => {
  const url = `${location.origin}${location.pathname}#${await pack([...files])}`;
  const say = (text) => {
    $("share").textContent = text;
    setTimeout(() => ($("share").textContent = "Copy link"), 2000);
  };
  if (url.length > 30_000) return say("Too large to link");
  history.replaceState(null, "", url);
  try {
    await navigator.clipboard.writeText(url);
    say("Copied");
  } catch {
    say("Link is in the address bar");
  }
};
examples.forEach((e, i) => $("example").append(new Option(e.name, i)));
$("example").onchange = ({ target }) => {
  history.replaceState(null, "", location.pathname);
  const { script, files } = examples[target.value];
  start(script, files);
};

newWorker();
let linked = null;
if (location.hash.length > 1) {
  try {
    linked = new Map(await unpack(location.hash.slice(1)));
  } catch {
    // Not one of our links; show the first example.
  }
}
if (typeof linked?.get(SCRIPT) === "string") {
  // Someone else wrote this script, but it can only use this page's memory.
  const { [SCRIPT]: script, ...data } = Object.fromEntries(linked);
  $("example").prepend(new Option("From the link", -1, true, true));
  $("example").options[0].disabled = true;
  start(script, data);
} else {
  start(examples[0].script, examples[0].files);
}
