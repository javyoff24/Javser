const starter = `// Welcome to the Javser Playground
fn main() {
    let language: string = "Javser"
    let year: int = 2026
    let first = 20
    let second = 22

    output("Hello from " + language)
    output("Year: " + year)
    output("20 + 22 = " + (first + second))
    output("Play. Build. Backend.")
}`;

window.javserEditorReady = (async () => {
  const [{EditorView, keymap, lineNumbers, highlightActiveLine, drawSelection, highlightActiveLineGutter}, {EditorState}, {defaultKeymap, history, historyKeymap, indentWithTab}, {StreamLanguage, HighlightStyle, syntaxHighlighting}, {tags}] = await Promise.all([
    import("https://esm.sh/@codemirror/view@6.36.5"),
    import("https://esm.sh/@codemirror/state@6.5.2"),
    import("https://esm.sh/@codemirror/commands@6.8.1"),
    import("https://esm.sh/@codemirror/language@6.11.3"),
    import("https://esm.sh/@lezer/highlight@1.2.1")
  ]);

  const javserLanguage = StreamLanguage.define({
    token(stream) {
      if (stream.eatSpace()) return null;
      if (stream.match("//")) { stream.skipToEnd(); return "comment"; }
      if (stream.match(/"(?:[^"\\]|\\.)*(?:"|$)/)) return "string";
      if (stream.match(/\b(?:fn|async|let|mut|return|if|else|for|from|to|step|while|loop|break|continue|try|catch|finally|throw|import|export|as|and|or|not|await)\b/)) return "keyword";
      if (stream.match(/\b(?:true|false|null)\b/)) return "bool";
      if (stream.match(/\b(?:string|str|int|integer|float|number|bool|boolean|any|array|list|map|object|Task)\b/)) return "typeName";
      if (stream.match(/\b\d+(?:\.\d+)?\b/)) return "number";
      if (stream.match(/[A-Za-z_][\w]*(?=\s*\()/)) return "function";
      if (stream.match(/[+\-*\/%=<>!|&]+/)) return "operator";
      if (stream.match(/[{}()[\],.:;]/)) return "punctuation";
      stream.next();
      return null;
    }
  });

  const theme = EditorView.theme({
    "&": {height:"100%", backgroundColor:"#080e18", color:"#d5e0ed", fontSize:"13px"},
    ".cm-scroller": {fontFamily:"'DM Mono', ui-monospace, monospace", lineHeight:"1.85", overflow:"auto"},
    ".cm-content": {padding:"17px 12px", caretColor:"#2dd4bf"},
    ".cm-gutters": {backgroundColor:"#080e18", color:"#52647a", border:"none"},
    ".cm-activeLineGutter": {backgroundColor:"#122033", color:"#b7c4d5"},
    ".cm-activeLine": {backgroundColor:"#ffffff08"},
    ".cm-cursor": {borderLeftColor:"#2dd4bf"},
    ".cm-selectionBackground, ::selection": {backgroundColor:"#245b6655 !important"},
    ".cm-focused": {outline:"none"},
    ".cm-tooltip": {backgroundColor:"#101b2a", color:"#d5e0ed", border:"1px solid #2a3a50"}
  }, {dark:true});

  const javserHighlight = HighlightStyle.define([
    {tag:tags.keyword,color:"#c792ea"},
    {tag:tags.typeName,color:"#82aaff"},
    {tag:tags.string,color:"#c3e88d"},
    {tag:tags.number,color:"#f78c6c"},
    {tag:tags.bool,color:"#ff9cac"},
    {tag:tags.comment,color:"#63758b",fontStyle:"italic"},
    {tag:tags.function,color:"#82d9ee"},
    {tag:tags.operator,color:"#89ddff"}
  ]);

  const host = document.querySelector("#code-editor-host");
  const fallback = document.querySelector("#code-editor");
  if (!host) throw new Error("Playground editor mount point is missing.");

  const state = EditorState.create({
    doc: starter,
    extensions: [
      lineNumbers(),
      highlightActiveLine(),
      highlightActiveLineGutter(),
      drawSelection(),
      history(),
      javserLanguage,
      syntaxHighlighting(javserHighlight),
      theme,
      keymap.of([...defaultKeymap, ...historyKeymap, indentWithTab]),
      EditorView.updateListener.of(update => {
        if (update.docChanged && fallback) fallback.value = update.state.doc.toString();
      })
    ]
  });
  const view = new EditorView({state, parent:host});
  if (fallback) fallback.value = starter;

  const api = {
    getValue: () => view.state.doc.toString(),
    setValue: value => view.dispatch({changes:{from:0,to:view.state.doc.length,insert:value}}),
    focus: () => view.focus(),
    view
  };
  window.javserEditor = api;
  return api;
})().catch(error => {
  console.error("Javser editor failed to load:", error);
  const host = document.querySelector("#code-editor-host");
  const fallback = document.querySelector("#code-editor");
  if (host && fallback) {
    fallback.hidden = false;
    fallback.style.display = "block";
    fallback.value = starter;
    host.replaceWith(fallback);
  }
  const api = {
    getValue: () => fallback?.value || "",
    setValue: value => { if (fallback) fallback.value = value; },
    focus: () => fallback?.focus()
  };
  window.javserEditor = api;
  return api;
});