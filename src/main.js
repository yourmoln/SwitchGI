const { invoke } = window.__TAURI__.core;

let switchSelectEl;
let logEl;
let basepath,cps,info;

async function serverSwitch() {
  let target_server = switchSelectEl.options[switchSelectEl.selectedIndex].value;
  info = await invoke("switch_config", { path: basepath, target: target_server });
  logEl.textContent = info;
  cps = await invoke("read_config", { path: basepath });
  document.querySelector("#server").textContent = cps;
}

window.addEventListener("DOMContentLoaded", () => {
  switchSelectEl = document.querySelector("#server-select");
  logEl = document.querySelector("#log");
  document.querySelector("#switch-form").addEventListener("submit", (e) => {
    e.preventDefault();
    serverSwitch();
  });
});

basepath = await invoke("get_genshin");
document.querySelector("#path").textContent = basepath;

cps = await invoke("read_config", { path: basepath });
document.querySelector("#server").textContent = cps;


