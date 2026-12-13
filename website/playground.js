(() => {
  const editor = document.querySelector("#code-editor");
  if (!editor) return;
  const output = document.querySelector("#output");
  const runButton = document.querySelector("#run-code");
  const status = document.querySelector("#run-status");
  const statusDot = document.querySelector("#status-dot");
  const numbers = document.querySelector("#line-numbers");
  const timing = document.querySelector("#execution-time");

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
  editor.value = starter;

  function updateLines() {
    const count = editor.value.split("\n").length;
    numbers.textContent = Array.from({length: count}, (_, i) => i + 1).join("\n");
    numbers.scrollTop = editor.scrollTop;
  }
  editor.addEventListener("input", updateLines);
  editor.addEventListener("scroll", () => { numbers.scrollTop = editor.scrollTop; });
  updateLines();

  function tokenize(source, lineNumber) {
    const tokens = [];
    let i = 0;
    while (i < source.length) {
      const c = source[i];
      if (/\s/.test(c)) { i++; continue; }
      if (c === "/" && source[i + 1] === "/") break;
      if (c === '"') {
        i++;
        let value = "", closed = false;
        while (i < source.length) {
          if (source[i] === '"') { i++; closed = true; break; }
          if (source[i] === "\\") {
            i++;
            const escaped = source[i++];
            const map = {n:"\n",t:"\t",r:"\r",'"':'"',"\\":"\\"};
            if (!(escaped in map)) throw new Error("Line " + lineNumber + ": unsupported string escape.");
            value += map[escaped];
          } else value += source[i++];
        }
        if (!closed) throw new Error("Line " + lineNumber + ": unterminated string.");
        tokens.push({type:"string", value}); continue;
      }
      const number = source.slice(i).match(/^\d+(?:\.\d+)?/);
      if (number) { tokens.push({type:"number", value:Number(number[0])}); i += number[0].length; continue; }
      const ident = source.slice(i).match(/^[A-Za-z_][A-Za-z0-9_]*/);
      if (ident) { tokens.push({type:"ident", value:ident[0]}); i += ident[0].length; continue; }
      const op = ["==","!=","<=",">=","&&","||"].find(x => source.startsWith(x,i));
      if (op) { tokens.push({type:"op",value:op}); i += op.length; continue; }
      if ("+-*/%()!,<>".includes(c)) { tokens.push({type:"op",value:c}); i++; continue; }
      throw new Error("Line " + lineNumber + ": unexpected character '" + c + "'.");
    }
    return tokens;
  }

  function evaluate(tokens, variables, lineNumber) {
    let pos = 0;
    const peek = () => tokens[pos];
    const take = () => tokens[pos++];
    function primary() {
      const token = take();
      if (!token) throw new Error("Line " + lineNumber + ": expected an expression.");
      if (token.type === "number" || token.type === "string") return token.value;
      if (token.type === "ident") {
        if (token.value === "true") return true;
        if (token.value === "false") return false;
        if (token.value === "null") return null;
        if (Object.prototype.hasOwnProperty.call(variables, token.value)) return variables[token.value];
        throw new Error("Line " + lineNumber + ": unknown variable '" + token.value + "'.");
      }
      if (token.value === "(") {
        const value = logicalOr();
        if (take()?.value !== ")") throw new Error("Line " + lineNumber + ": expected ')'.");
        return value;
      }
      if (token.value === "-" || token.value === "!") {
        const value = primary();
        if (token.value === "-") {
          if (typeof value !== "number") throw new Error("Line " + lineNumber + ": unary '-' requires a number.");
          return -value;
        }
        return !value;
      }
      throw new Error("Line " + lineNumber + ": unexpected token '" + token.value + "'.");
    }
    function binary(next, operators, apply) {
      let left = next();
      while (peek() && operators.includes(peek().value)) {
        const op = take().value;
        left = apply(op, left, next());
      }
      return left;
    }
    const factor = () => binary(primary, ["*","/","%"], (op,a,b) => {
      if (typeof a !== "number" || typeof b !== "number") throw new Error("Line " + lineNumber + ": arithmetic requires numbers.");
      if ((op === "/" || op === "%") && b === 0) throw new Error("Line " + lineNumber + ": division by zero.");
      return op === "*" ? a*b : op === "/" ? a/b : a%b;
    });
    const term = () => binary(factor, ["+","-"], (op,a,b) => {
      if (op === "+" && (typeof a === "string" || typeof b === "string")) return String(a) + String(b);
      if (typeof a !== "number" || typeof b !== "number") throw new Error("Line " + lineNumber + ": '+' and '-' require numbers (or strings with '+').");
      return op === "+" ? a+b : a-b;
    });
    const compare = () => binary(term, ["<",">","<=",">="], (op,a,b) => {
      if (typeof a !== typeof b || !["number","string"].includes(typeof a)) throw new Error("Line " + lineNumber + ": incompatible comparison.");
      return op === "<" ? a<b : op === ">" ? a>b : op === "<=" ? a<=b : a>=b;
    });
    const equality = () => binary(compare, ["==","!="], (op,a,b) => op === "==" ? a===b : a!==b);
    const logicalAnd = () => binary(equality, ["&&"], (op,a,b) => Boolean(a && b));
    const logicalOr = () => binary(logicalAnd, ["||"], (op,a,b) => Boolean(a || b));
    const value = logicalOr();
    if (pos !== tokens.length) throw new Error("Line " + lineNumber + ": unexpected token '" + tokens[pos].value + "'.");
    return value;
  }

  function run(source) {
    const variables = Object.create(null);
    const lines = source.replace(/\r/g, "").split("\n");
    const logs = [];
    let insideMain = false;
    let sawMain = false;
    let closedMain = false;

    lines.forEach((original, index) => {
      const lineNumber = index + 1;
      let line = original.trim();
      if (!line || line.startsWith("//")) return;
      if (/^fn\s+main\s*\(\)\s*\{\s*$/.test(line)) {
        if (sawMain) throw new Error("Line " + lineNumber + ": duplicate main function.");
        sawMain = true; insideMain = true; return;
      }
      if (line === "}" && insideMain) { insideMain = false; closedMain = true; return; }
      if (/^fn\b/.test(line) || line === "{" || line === "}") {
        throw new Error("Line " + lineNumber + ": functions and blocks are not supported in this browser preview.");
      }
      if (sawMain && !insideMain) throw new Error("Line " + lineNumber + ": code must be inside fn main().");
      line = line.replace(/;$/, "").trim();
      const declaration = line.match(/^let\s+([A-Za-z_][A-Za-z0-9_]*)(?:\s*:\s*(string|int|float|bool))?\s*=\s*(.+)$/);
      if (declaration) {
        const [, name, declaredType, expression] = declaration;
        if (Object.prototype.hasOwnProperty.call(variables, name)) throw new Error("Line " + lineNumber + ": variable '" + name + "' is already declared.");
        const value = evaluate(tokenize(expression, lineNumber), variables, lineNumber);
        const type = typeof value === "string" ? "string" : typeof value === "boolean" ? "bool" : typeof value === "number" ? (Number.isInteger(value) ? "int" : "float") : "null";
        if (declaredType && !(declaredType === type || declaredType === "float" && type === "int")) {
          throw new Error("Line " + lineNumber + ": type mismatch; expected " + declaredType + ", got " + type + ".");
        }
        variables[name] = value;
        return;
      }
      const outputCall = line.match(/^(output|print)\s*\((.*)\)\s*$/);
      if (outputCall) {
        logs.push(String(evaluate(tokenize(outputCall[2], lineNumber), variables, lineNumber)));
        return;
      }
      throw new Error("Line " + lineNumber + ": unsupported statement. Try 'let name = value' or 'output(value)'.");
    });
    if (insideMain) throw new Error("The main function is missing its closing '}'.");
    return logs;
  }

  function showResult(kind, message, duration) {
    output.textContent = message;
    output.className = kind;
    status.textContent = kind === "error" ? "Error" : "Finished";
    statusDot.className = "status-dot " + kind;
    timing.textContent = duration.toFixed(2) + " ms · browser preview";
  }

  function execute() {
    const start = performance.now();
    status.textContent = "Running…";
    statusDot.className = "status-dot";
    runButton.disabled = true;
    runButton.textContent = "Running…";
    try {
      const lines = run(editor.value);
      const duration = performance.now() - start;
      showResult("success", lines.length ? lines.join("\n") : "Program finished successfully (no output).", duration);
    } catch (error) {
      showResult("error", error instanceof Error ? error.message : String(error), performance.now() - start);
    } finally {
      runButton.disabled = false;
      runButton.innerHTML = '<span aria-hidden="true">▶</span> Run code';
    }
  }

  runButton.addEventListener("click", execute);
  editor.addEventListener("keydown", event => {
    if ((event.ctrlKey || event.metaKey) && event.key === "Enter") { event.preventDefault(); execute(); }
    if (event.key === "Tab") {
      event.preventDefault();
      const start = editor.selectionStart, end = editor.selectionEnd;
      editor.setRangeText("    ", start, end, "end");
      updateLines();
    }
  });
  document.querySelector("#load-example").addEventListener("click", () => { editor.value = starter; updateLines(); });
  document.querySelector("#reset-code").addEventListener("click", () => { editor.value = ""; updateLines(); editor.focus(); });
  document.querySelector("#clear-output").addEventListener("click", () => {
    output.textContent = "Output cleared.";
    output.className = "";
    status.textContent = "Ready";
    statusDot.className = "status-dot";
    timing.textContent = "No execution yet";
  });
  document.querySelector("#copy-code").addEventListener("click", async event => {
    const button = event.currentTarget;
    try {
      await navigator.clipboard.writeText(editor.value);
      button.textContent = "Copied!";
    } catch {
      editor.focus(); editor.select(); document.execCommand("copy"); button.textContent = "Copied!";
    }
    setTimeout(() => { button.textContent = "Copy code"; }, 1300);
  });
})();