const el = (id) => document.getElementById(id);
el("error").textContent = new URLSearchParams(location.search).get("error") || "";

// Called by the app with where the update stands.
window.updateStatus = (s) => {
  const mb = (n) => Math.round(n / 1048576);
  const text = {
    idle: "Looking for a newer version…",
    checking: "Looking for a newer version…",
    current: "This is the newest version. Close this window and try again.",
    available: `Version ${s.version} is available and may fix this.`,
    downloading: `Downloading ${s.version}… ${mb(s.received || 0)}${s.total ? ` of ${mb(s.total)}` : ""} MB`,
    installing: `Installing ${s.version}. zack restarts by itself.`,
    error: s.message,
  }[s.state];
  if (el("status").textContent !== text) el("status").textContent = text;
  const act = el("act");
  act.hidden = !["available", "error", "current"].includes(s.state);
  act.textContent = s.state === "available" ? "Update now" : "Look again";
  act.href = `https://app.zack.invalid/${s.state === "available" ? "install" : "check"}`;
};
