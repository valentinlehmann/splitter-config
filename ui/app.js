import { parse } from "./status.js";
const $ = (id) => document.getElementById(id);
const { invoke } = window.__TAURI__.core;
let polling = null;
let port = "",
  busy = false,
  last = 0,
  count = 0,
  pinned = "";
const request = (command, data = null) =>
  invoke("request", { port, command, data });
function message(text, error = false) {
  for (const id of ["notice", "detail"]) {
    $(id).textContent = text;
    $(id).classList.toggle("error", error);
  }
}
function record(cmd, text) {
  $("log").textContent = (
    "› " +
    cmd +
    "\n" +
    text +
    "\n\n" +
    $("log").textContent
  ).slice(0, 32000);
  $("log").scrollTop = 0;
}
function socket(label, state, live) {
  const node = document.createElement("div");
  node.className = "socket" + (live ? " live" : "");
  node.innerHTML = "<b></b>" + label + "<i></i><span></span>";
  node.querySelector("span").textContent = state;
  return node;
}
function render(reply) {
  const s = parse(reply);
  $("offline").hidden = true;
  $("device").hidden = false;
  $("model").textContent = "PureTools 1 × " + reply.count + " splitter";
  $("info").textContent = reply.firmware || "Firmware unknown";
  $("temp").textContent =
    (reply.temperature.match(/-?\d+/)?.[0] ?? "—") + " °C";
  $("power").textContent = "· Power " + s.power;
  $("sockets").replaceChildren(
    socket("IN 1", s.input, /^(sync|connect)$/i.test(s.input)),
  );
  $("outputs").replaceChildren();
  if (count !== reply.count) {
    count = reply.count;
    $("target").replaceChildren(
      new Option("All outputs", "0"),
      ...s.outputs.map((o) => new Option("Output " + o.n, o.n)),
    );
  }
  for (const o of s.outputs) {
    const connected = o.link === "connect";
    const state = connected
      ? "Connected"
      : o.link === "disconnect"
        ? "Disconnected"
        : "Unknown";
    $("sockets").append(socket("OUT " + o.n, state, connected));
    const row = document.createElement("div");
    row.className = "output";
    const enabled = o.stream === "enable",
      known = enabled || o.stream === "disable";
    row.innerHTML =
      "<strong>OUT " +
      o.n +
      '</strong><span class="' +
      (connected ? "connected" : "") +
      '">' +
      state +
      "</span><span>HDCP " +
      o.hdcp +
      "</span>";
    const button = document.createElement("button");
    button.textContent = known ? (enabled ? "Enabled" : "Disabled") : "Enable";
    button.dataset.cmd =
      "s output " + o.n + " stream " + (enabled ? "0!" : "1!");
    button.setAttribute("aria-label", "Output " + o.n + " stream");
    if (known) {
      button.setAttribute("role", "switch");
      button.setAttribute("aria-checked", enabled);
      const toggle = document.createElement("i");
      toggle.className = "switch";
      button.append(toggle);
    }
    row.append(button);
    $("outputs").append(row);
  }
  $("description").textContent = {
    Off: "Off for Blackmagic gear. Protected video may be unavailable.",
    On: "On for protected video. Blackmagic gear may lose signal.",
    Unknown: "HDCP state unconfirmed. Refresh to retry.",
  }[s.hdcp];
  document
    .querySelectorAll(".segment button")
    .forEach((b, i) =>
      b.setAttribute("aria-pressed", s.hdcp === ["Off", "On"][i]),
    );
  $("updated").textContent = "Last read " + new Date().toLocaleTimeString();
  if (reply.warnings.length) message(reply.warnings.join(" "), true);
}
function offline() {
  port = "";
  $("device").hidden = true;
  $("offline").hidden = false;
  $("search").textContent = pinned
    ? "Waiting for " + pinned
    : "No splitter detected";
  if ($("advanced").open) $("advanced").close();
}
async function refresh() {
  try {
    render(await request("refresh"));
  } catch (e) {
    offline();
    throw e;
  }
}
async function scan() {
  const { ports, errors } = await invoke("scan");
  $("port").replaceChildren(...ports.map((p) => new Option(p, p)));
  if (!ports.length) $("port").add(new Option("No USB splitter", ""));
  if (pinned && !ports.includes(pinned))
    $("port").add(new Option(pinned + " (offline)", pinned));
  port = pinned || (ports.includes(port) ? port : ports[0]);
  if (!ports.includes(port)) {
    offline();
    if (pinned) $("port").value = pinned;
    message(errors.join(" "), true);
    return;
  }
  pinned = port;
  $("port").value = port;
  message("");
  await refresh();
}
async function run(action) {
  if (busy) {
    if ($("port").value !== port) $("port").value = port;
    return;
  }
  busy = true;
  $("updated").textContent = "Reading device…";
  $("port").disabled = true;
  try {
    await action();
  } catch (e) {
    message(String(e), true);
  } finally {
    busy = false;
    last = Date.now();
    $("port").disabled = false;
  }
}
function confirmChange(cmd) {
  let risk = "";
  if (cmd === "reset!")
    risk =
      "Factory reset can erase saved settings and restore output HDCP. Check Blackmagic equipment afterward.";
  if (cmd === "reboot!" || cmd === "power 0!")
    risk = "All displays will lose signal.";
  if (cmd.includes(" stream 0!"))
    risk = "This will interrupt video on the selected output or outputs.";
  if (cmd.includes(" bypass "))
    risk = "Changing video processing may interrupt the selected displays.";
  if (cmd === "s user edid!")
    risk =
      "This experimental transfer can overwrite your custom EDID and disrupt video. Continue only on supported firmware with a backup.";
  if (!risk) return true;
  $("question").textContent = "Send " + cmd + " to " + port + "?";
  $("risk").textContent = risk;
  const dialog = $("confirm");
  dialog.returnValue = "cancel";
  dialog.showModal();
  return new Promise(
    (resolve) => (dialog.onclose = () => resolve(dialog.returnValue === "yes")),
  );
}
async function execute(cmd, data) {
  const selected = port;
  if (polling) await polling;
  if (!port || port !== selected) return;
  if (busy) return message("Wait for the current command to finish.", true);
  run(async () => {
    if (!(await confirmChange(cmd))) {
      $("updated").textContent = "Cancelled";
      return;
    }
    message("Sending " + cmd + "…");
    try {
      const r = await request(cmd, data);
      record(cmd, r.response);
      message(
        r.hdcp
          ? "Confirmed · Output HDCP " + parse(r).hdcp
          : cmd === "reset!"
            ? "Reset requested. Check HDCP after restart."
            : r.response.split("\n")[0],
      );
    } catch (e) {
      record(cmd, String(e));
      message(String(e), true);
    }
    if (["reset!", "reboot!"].includes(cmd))
      await new Promise((resolve) => setTimeout(resolve, 3500));
    await refresh();
  });
}
document.addEventListener("click", (event) => {
  const cmd = event.target.closest("[data-cmd]")?.dataset.cmd;
  if (cmd) execute(cmd);
});
$("more").onclick = () => $("advanced").showModal();
$("close").onclick = () => $("advanced").close();
$("clear").onclick = () => ($("log").textContent = "");
$("scan").onclick = () =>
  run(() => {
    pinned = "";
    return scan();
  });
$("port").onchange = () =>
  run(() => {
    port = pinned = $("port").value;
    message("");
    return refresh();
  });
$("refresh").onclick = () =>
  run(() => {
    message("");
    return refresh();
  });
$("send").onclick = () => execute($("query").value);
$("stream").onclick = () =>
  execute("r output " + $("target").value + " stream!");
$("bypass").onclick = () =>
  execute("s output " + $("target").value + " bypass 1!");
$("process").onclick = () =>
  execute("s output " + $("target").value + " bypass 0!");
$("upload").onclick = async () => {
  const file = $("file").files[0];
  if (file?.size !== 256)
    return message("Choose a 256-byte binary EDID file.", true);
  try {
    execute(
      "s user edid!",
      Array.from(new Uint8Array(await file.arrayBuffer())),
    );
  } catch (e) {
    message(String(e), true);
  }
};
run(scan);
setInterval(() => {
  if (!busy && Date.now() - last >= 5000 && (!port || $("poll").checked))
    polling = run(port ? refresh : scan).finally(() => {
      polling = null;
    });
}, 500);
