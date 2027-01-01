import { colorErrors, colorScript } from "./colors.js";
import { lessons } from "./lessons.js";

const $ = (id) => document.getElementById(id);
const SCRIPT = "main.qtl";
/** What the reader wrote in each lesson, while the page is open. */
const written = lessons.map((l) => l.script);
let at = 0;
let open = SCRIPT;
let worker, waiting = null;

// Which lessons are done stays in this browser, if it allows that.
let done = [];
try {
  done = JSON.parse(localStorage.getItem("quartile-lessons") ?? "[]");
} catch {}

function finish(title) {
  if (!done.includes(title)) done.push(title);
  try {
    localStorage.setItem("quartile-lessons", JSON.stringify(done));
  } catch {}
  list();
}

/** Text in which words in backquotes are code. */
function prose(text) {
  return text.split("`").map((part, i) => {
    if (i % 2 === 0) return part;
    const code = document.createElement("code");
    code.append(...colorScript(part));
    return code;
  });
}

function list() {
  $("lesson").replaceChildren(...lessons.map((l, i) => {
    return new Option(`${i + 1}. ${l.title}${done.includes(l.title) ? " ✓" : ""}`, i, false, i === at);
  }));
}

function paint() {
  const text = $("text").value;
  $("paint").replaceChildren(...(open === SCRIPT ? colorScript(text) : [text]), "\n");
  follow();
}

function follow() {
  $("paint").scrollTop = $("text").scrollTop;
  $("paint").scrollLeft = $("text").scrollLeft;
}

function tab(name) {
  open = name;
  const names = [SCRIPT, ...Object.keys(lessons[at].files)];
  $("tabs").replaceChildren(...names.map((file) => {
    const button = document.createElement("button");
    button.role = "tab";
    button.textContent = file;
    button.ariaSelected = String(file === name);
    button.onclick = () => tab(file);
    return button;
  }));
  $("text").value = name === SCRIPT ? written[at] : lessons[at].files[name];
  $("text").readOnly = name !== SCRIPT;
  paint();
}

function lesson(i) {
  stop();
  at = i;
  const { title, text, task } = lessons[i];
  $("title").textContent = title;
  $("lead").replaceChildren(...text.map((t) => {
    const p = document.createElement("p");
    p.append(...prose(t));
    return p;
  }));
  $("task").replaceChildren(...prose(task));
  $("help").hidden = true;
  $("back").disabled = i === 0;
  $("next").textContent = i + 1 < lessons.length ? "Next lesson" : "To the playground";
  $("output").textContent = "Run the script to see what it does.";
  verdict("", "");
  history.replaceState(null, "", `#${i + 1}`);
  list();
  tab(SCRIPT);
  scrollTo(0, 0);
}

function verdict(kind, text) {
  $("verdict").className = kind;
  $("verdict").replaceChildren(...prose(text));
}

function stop() {
  worker?.terminate();
  worker = new Worker("worker.js");
  worker.onmessage = ({ data }) => waiting?.(data);
  waiting = null;
  $("run").textContent = "Run";
}

function output(script) {
  const files = Object.entries(lessons[at].files);
  return new Promise((resolve) => {
    waiting = resolve;
    worker.postMessage({ id: 0, script, files, tests: false, trace: false });
  });
}

async function run() {
  if (waiting) {
    stop();
    $("output").textContent = "stopped";
    return;
  }
  $("run").textContent = "Stop";
  verdict("", "");
  const { answer, title } = lessons[at];
  const got = await output(written[at]);
  $("output").replaceChildren(...colorErrors(got.output || "(the script printed nothing)"));
  if (got.ok) {
    const want = await output(answer);
    if (got.output === want.output) {
      verdict("right", at + 1 < lessons.length ? "Correct. On to the next lesson." : "Correct. That was the last lesson.");
      finish(title);
    } else {
      verdict("almost", "It runs, but this is not the result of the task yet.");
    }
  } else {
    verdict("almost", "The script stopped with an error. The message says where, and often what to do.");
  }
  waiting = null;
  $("run").textContent = "Run";
}

$("text").oninput = () => {
  if (open === SCRIPT) written[at] = $("text").value;
  paint();
};
$("text").onscroll = follow;
$("run").onclick = run;
document.addEventListener("keydown", (e) => {
  if (e.key === "Enter" && (e.ctrlKey || e.metaKey) && !waiting) {
    e.preventDefault();
    run();
  }
});
$("hint").onclick = () => {
  $("help").replaceChildren(...prose(lessons[at].hint));
  $("help").hidden = false;
};
$("answer").onclick = () => {
  written[at] = lessons[at].answer;
  tab(SCRIPT);
};
$("back").onclick = () => lesson(at - 1);
$("next").onclick = () => {
  if (at + 1 < lessons.length) lesson(at + 1);
  else location.href = "./";
};
$("lesson").onchange = ({ target }) => lesson(Number(target.value));

const linked = Number(location.hash.slice(1)) - 1;
lesson(lessons[linked] ? linked : 0);
