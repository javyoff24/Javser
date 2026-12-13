(() => {
  const output = document.querySelector("#output");
  const runButton = document.querySelector("#run-code");
  const status = document.querySelector("#run-status");
  const statusDot = document.querySelector("#status-dot");
  const timing = document.querySelector("#execution-time");
  const API_URL = "https://javser-playground-runtime.onrender.com";

  const editorReady = () => window.javserEditorReady || Promise.resolve(window.javserEditor);
  const setStatus = (kind, label) => {
    status.textContent = label;
    statusDot.className = "status-dot" + (kind ? " " + kind : "");
  };

  async function execute() {
    runButton.disabled = true;
    runButton.textContent = "Connecting…";
    setStatus("", "Connecting to Rust runtime…");
    output.className = "";
    output.textContent = "The free runtime may need a moment to wake up after inactivity.";
    const started = performance.now();
    let timeout;
    const controller = new AbortController();
    timeout = window.setTimeout(() => controller.abort(), 120000);
    try {
      const editor = await editorReady();
      const code = editor.getValue();
      setStatus("", "Running Rust interpreter…");
      runButton.textContent = "Running…";
      const response = await fetch(API_URL + "/run", {
        method:"POST",
        headers:{"Content-Type":"application/json"},
        body:JSON.stringify({code}),
        signal:controller.signal
      });
      const data = await response.json();
      if (!response.ok) throw new Error(data.error || "Runtime request failed (" + response.status + ").");
      const duration = performance.now() - started;
      const sections = [];
      if (data.output) sections.push(data.output);
      if (data.result !== null && data.result !== undefined) sections.push("=> " + data.result);
      if (data.success) {
        output.textContent = sections.join("\n") || "Program finished successfully (no output).";
        output.className = "success";
        setStatus("success", "Finished");
      } else {
        if (data.error) sections.push(data.error);
        output.textContent = sections.join("\n") || "Program failed.";
        output.className = "error";
        setStatus("error", "Runtime error");
      }
      timing.textContent = (duration / 1000).toFixed(2) + " s · Rust AST · " + (data.steps ?? 0) + " steps";
    } catch (error) {
      const message = error.name === "AbortError"
        ? "The runtime took too long to respond. Please try again."
        : error instanceof TypeError
          ? "Could not reach the Javser runtime. It may be waking up; try again shortly."
          : error.message;
      output.textContent = message;
      output.className = "error";
      setStatus("error", "Connection error");
      timing.textContent = "Execution unavailable";
    } finally {
      window.clearTimeout(timeout);
      runButton.disabled = false;
      runButton.innerHTML = '<span aria-hidden="true">▶</span> Run code';
    }
  }

  runButton.addEventListener("click", execute);
  document.querySelector("#load-example").addEventListener("click", async () => {
    const editor = await editorReady();
    editor.setValue(`// Try changing the values and run again.
fn main() {
    let base: int = 12
    let multiplier: int = 4
    let total = base * multiplier
    output("Total: " + to_string(total))
    if total > 40 {
        output("The condition is true.")
    }
}`);
    editor.focus();
  });
  document.querySelector("#reset-code").addEventListener("click", async () => {
    const editor = await editorReady();
    editor.setValue("");
    editor.focus();
  });
  document.querySelector("#clear-output").addEventListener("click", () => {
    output.textContent = "Output cleared.";
    output.className = "";
    setStatus("", "Ready");
    timing.textContent = "No execution yet";
  });
  document.querySelector("#copy-code").addEventListener("click", async event => {
    const button = event.currentTarget;
    try {
      const editor = await editorReady();
      await navigator.clipboard.writeText(editor.getValue());
      button.textContent = "Copied!";
    } catch {
      button.textContent = "Copy failed";
    }
    window.setTimeout(() => { button.textContent = "Copy code"; }, 1300);
  });

  document.addEventListener("keydown", event => {
    if ((event.ctrlKey || event.metaKey) && event.key === "Enter") {
      event.preventDefault();
      execute();
    }
  });
})();