const starter = \`// Welcome to the Javser Playground
fn main() {
    let language: string = "Javser"
    let year: int = 2026
    let first = 20
    let second = 22

    output("Hello from " + language)
    output("Year: " + year)
    output("20 + 22 = " + (first + second))
    output("Play. Build. Backend.")
}\`;

(() => {
  const host = document.querySelector("#code-editor-host");
  if (!host) {
    window.javserEditorReady = Promise.reject(new Error("Editor host not found"));
    return;
  }

  // Use a native textarea for reliable keyboard/mobile input. A synchronized
  // highlighted layer underneath provides syntax colors without CDN modules.
  host.innerHTML = "";
  host.classList.add("javser-native-editor");

  const highlight = document.createElement("pre");
  highlight.className = "javser-highlight-layer";
  highlight.setAttribute("aria-hidden", "true");

  const input = document.createElement("textarea");
  input.className = "javser-input-layer";
  input.id = "javser-code-input";
  input.setAttribute("aria-label", "Javser code editor");
  input.setAttribute("autocapitalize", "off");
  input.setAttribute("autocomplete", "off");
  input.setAttribute("autocorrect", "off");
  input.setAttribute("spellcheck", "false");
  input.setAttribute("wrap", "off");
  input.value = starter;

  const escapeHtml = value => value.replace(/[&<>"]/g, char => ({
    "&":"&amp;", "<":"&lt;", ">":"&gt;", '"':"&quot;"
  })[char]);

  const tokenPattern = /(\/\/.*$|"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*'|\b(?:fn|async|let|mut|return|if|else|for|from|to|step|while|loop|break|continue|try|catch|finally|throw|import|export|as|and|or|not|await)\b|\b(?:true|false|null)\b|\b(?:string|str|int|integer|float|number|bool|boolean|any|array|list|map|object|Task)\b|\b\d+(?:\.\d+)?\b|\b[A-Za-z_]\w*(?=\s*\()|[+\-*\/%=<>!|&]+)/gm;
  function renderHighlighted(source) {
    let result = "";
    let last = 0;
    for (const match of source.matchAll(tokenPattern)) {
      const token = match[0];
      const index = match.index;
      result += escapeHtml(source.slice(last, index));
      let cls = "tok-operator";
      if (token.startsWith("//")) cls = "tok-comment";
      else if (token[0] === '"' || token[0] === "'") cls = "tok-string";
      else if (/^(true|false|null)$/.test(token)) cls = "tok-bool";
      else if (/^(string|str|int|integer|float|number|bool|boolean|any|array|list|map|object|Task)$/.test(token)) cls = "tok-type";
      else if (/^\d/.test(token)) cls = "tok-number";
      else if (/^(fn|async|let|mut|return|if|else|for|from|to|step|while|loop|break|continue|try|catch|finally|throw|import|export|as|and|or|not|await)$/.test(token)) cls = "tok-keyword";
      else if (/^[A-Za-z_]/.test(token)) cls = "tok-function";
      result += '<span class="' + cls + '">' + escapeHtml(token) + '</span>';
      last = index + token.length;
    }
    result += escapeHtml(source.slice(last));
    // Keep an extra line so the caret can sit on a new final line.
    return result + (source.endsWith("\n") ? " " : "\n ");
  }

  function sync() {
    highlight.innerHTML = renderHighlighted(input.value);
    highlight.scrollTop = input.scrollTop;
    highlight.scrollLeft = input.scrollLeft;
  }
  input.addEventListener("input", sync);
  input.addEventListener("scroll", sync, { passive: true });
  input.addEventListener("keydown", event => {
    if (event.key === "Tab") {
      event.preventDefault();
      const start = input.selectionStart;
      const end = input.selectionEnd;
      input.setRangeText("    ", start, end, "end");
      input.dispatchEvent(new Event("input", {bubbles:true}));
    }
  });

  host.append(highlight, input);
  sync();

  const api = {
    getValue: () => input.value,
    setValue: value => {
      input.value = String(value ?? "");
      sync();
    },
    focus: () => input.focus(),
    view: input
  };
  window.javserEditor = api;
  window.javserEditorReady = Promise.resolve(api);
})();