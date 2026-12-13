const PARTS = [
["Part 01","Language Foundations","part-01-language-foundations.md"],["Part 02","Operators","part-02-operators.md"],["Part 03","Conditions","part-03-conditions.md"],["Part 04","Loops","part-04-loops.md"],["Part 05","Functions","part-05-functions.md"],["Part 06","Data Structures","part-06-data-structures.md"],["Part 07","Error Handling","part-07-error-handling.md"],["Part 08","Runtime","part-08-runtime.md"],["Part 09","Parser & AST","part-09-parser-ast.md"],["Part 10","Direct AST Interpreter","part-10-direct-ast-interpreter.md"],["Part 11","Static Type System","part-11-type-system.md"],["Part 12","Modules & Imports","part-12-modules-and-imports.md"],["Part 13","HTTP Server","part-13-backend-api-http-server.md"],["Part 14","Database & SQL","part-14-database-sql.md"],["Part 15","Middleware & Authentication","part-15-middleware-authentication.md"],["Part 16","Built-in Functions","part-16-built-in-functions.md"],["Part 17","Async & Await","part-17-async-await.md"],["Part 18","Standard Library","part-18-standard-library.md"],["Part 19","Package Manager","part-19-package-manager.md"],["Part 20","Testing Framework","part-20-testing-framework.md"],["Part 21","Debugger","part-21-debugger.md"],["Part 22","HTTP Client","part-22-http-client.md"],["Part 23","Async HTTP","part-23-async-http.md"],["Part 24","Source-level Database","part-24-source-database.md"],["Part 25","WebSocket","part-25-websocket.md"],["Part 26","Security","part-26-security.md"],["Part 27","Logging & Monitoring","part-27-logging-monitoring.md"],["Part 28","Configuration","part-28-configuration-management.md"],["Part 29","Rate Limiting","part-29-rate-limiting.md"],
  ["Part 30","Getting Started","part-30-getting-started.md"],
  ["Part 31","Language Overview","part-31-language-overview.md"],
  ["Part 32","CLI Reference","part-32-cli-reference.md"],
  ["Part 33","Backend Development","part-33-backend-development.md"],
  ["Part 34","Project Structure","part-34-project-structure.md"],
  ["Part 35","Troubleshooting","part-35-troubleshooting.md"],
  ["Part 36","Complete Language Grammar","part-36-language-grammar.md"]
];

const prefersReducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)").matches;

// Accessible mobile navigation.
document.querySelectorAll(".nav").forEach(nav => {
  const links = nav.querySelector(".navlinks");
  if (!links) return;
  const toggle = document.createElement("button");
  toggle.className = "mobile-nav-toggle";
  toggle.type = "button";
  toggle.setAttribute("aria-label", "Toggle navigation");
  toggle.setAttribute("aria-expanded", "false");
  toggle.innerHTML = "<span></span>";
  nav.append(toggle);
  const close = () => {
    links.classList.remove("is-open");
    toggle.setAttribute("aria-expanded", "false");
  };
  toggle.addEventListener("click", () => {
    const open = toggle.getAttribute("aria-expanded") !== "true";
    toggle.setAttribute("aria-expanded", String(open));
    links.classList.toggle("is-open", open);
  });
  links.addEventListener("click", event => {
    if (event.target.closest("a")) close();
  });
  document.addEventListener("keydown", event => {
    if (event.key === "Escape") close();
  });
  window.addEventListener("resize", () => {
    if (window.innerWidth > 640) close();
  }, { passive: true });
});

// Reveal sections as they enter the viewport; no dependency required.
if (!prefersReducedMotion && "IntersectionObserver" in window) {
  const revealTargets = document.querySelectorAll(".section-head,.feature,.step,.callout,.doc-toolbar,.doc-title");
  revealTargets.forEach(el => el.classList.add("reveal"));
  const observer = new IntersectionObserver(entries => {
    entries.forEach(entry => {
      if (!entry.isIntersecting) return;
      entry.target.classList.add("is-visible");
      observer.unobserve(entry.target);
    });
  }, { threshold: 0.12, rootMargin: "0px 0px -35px 0px" });
  revealTargets.forEach(el => observer.observe(el));
}

// Apply the same MacBook-style frame to code examples on the landing page.
document.querySelectorAll("main .terminal").forEach((terminal, index) => {
  const pre = terminal.querySelector("pre");
  if (!pre || terminal.classList.contains("code-window")) return;
  terminal.classList.add("code-window", "home-code-window");

  const oldHead = terminal.querySelector(".terminal-head");
  const filenameText = oldHead?.querySelector("span")?.textContent?.trim() || (index === 0 ? "hello.jvs" : "terminal");
  const isShell = index !== 0;
  const header = document.createElement("div");
  header.className = "code-window-bar";

  const traffic = document.createElement("div");
  traffic.className = "code-traffic";
  traffic.setAttribute("aria-hidden", "true");
  ["red", "yellow", "green"].forEach(color => {
    const dot = document.createElement("span");
    dot.className = "code-dot " + color;
    traffic.append(dot);
  });

  const filename = document.createElement("span");
  filename.className = "code-filename";
  filename.textContent = filenameText;

  const language = document.createElement("span");
  language.className = "code-language";
  language.textContent = isShell ? "SHELL" : "JAVSER";

  const copy = document.createElement("button");
  copy.className = "code-copy";
  copy.type = "button";
  copy.textContent = "Copy";
  copy.setAttribute("aria-label", "Copy code");
  copy.addEventListener("click", async () => {
    try {
      await navigator.clipboard.writeText(pre.innerText);
    } catch {
      const temporary = document.createElement("textarea");
      temporary.value = pre.innerText;
      temporary.style.position = "fixed";
      temporary.style.opacity = "0";
      document.body.append(temporary);
      temporary.select();
      document.execCommand("copy");
      temporary.remove();
    }
    copy.textContent = "Copied!";
    window.setTimeout(() => { copy.textContent = "Copy"; }, 1400);
  });

  header.append(traffic, filename, language, copy);
  oldHead?.replaceWith(header);
  if (!oldHead) terminal.prepend(header);

  if (isShell) {
    const code = document.createElement("code");
    code.className = "language-bash";
    code.textContent = pre.textContent;
    pre.replaceChildren(code);
    if (window.hljs?.highlightElement) window.hljs.highlightElement(code);
  }
});

const list = document.querySelector("#part-list");
if (list) {
  const input = document.querySelector("#doc-search");
  const content = document.querySelector("#doc-content");
  const title = document.querySelector("#doc-title");
  const previousButton = document.querySelector("#doc-prev");
  const nextButton = document.querySelector("#doc-next");
  const editGuide = document.querySelector("#edit-guide");
  const category = document.querySelector("#doc-category");
  let activePart = null;
  let requestNumber = 0;

  previousButton?.addEventListener("click", () => {
    const index = PARTS.findIndex(item => item[2] === activePart?.[2]);
    if (index > 0) loadDoc(PARTS[index - 1], true);
  });
  nextButton?.addEventListener("click", () => {
    const index = PARTS.findIndex(item => item[2] === activePart?.[2]);
    if (index >= 0 && index < PARTS.length - 1) loadDoc(PARTS[index + 1], true);
  });

  const renderList = (filter = "") => {
    const query = filter.trim().toLocaleLowerCase();
    list.replaceChildren();
    const matches = PARTS.filter(part => (part[0] + " " + part[1]).toLocaleLowerCase().includes(query));
    if (!matches.length) {
      const empty = document.createElement("p");
      empty.className = "empty";
      empty.textContent = "No guides match your search.";
      list.append(empty);
      return;
    }
    matches.forEach(part => {
      const link = document.createElement("a");
      link.className = "doc-link";
      link.href = "#" + part[2];
      link.textContent = part[0] + " · " + part[1];
      link.setAttribute("aria-current", activePart?.[2] === part[2] ? "page" : "false");
      if (activePart?.[2] === part[2]) link.classList.add("active");
      link.addEventListener("click", event => {
        event.preventDefault();
        loadDoc(part, true);
      });
      list.append(link);
    });
  };

  async function loadDoc(part, updateHash = false) {
    const selected = part || PARTS.find(item => item[2] === decodeURIComponent(location.hash.slice(1))) || PARTS[0];
    if (!selected) return;
    activePart = selected;
    const selectedIndex = PARTS.findIndex(item => item[2] === selected[2]);
    if (previousButton) previousButton.disabled = selectedIndex <= 0;
    if (nextButton) nextButton.disabled = selectedIndex < 0 || selectedIndex >= PARTS.length - 1;
    if (editGuide) editGuide.href = "https://github.com/javyoff24/Javser/blob/main/docs/parts/" + selected[2];
    if (category) category.textContent = selected[0].toUpperCase() + " / GUIDE";
    const currentRequest = ++requestNumber;
    title.textContent = selected[0] + " / " + selected[1];
    content.innerHTML = '<p class="loading" role="status">Loading documentation…</p>';
    renderList(input?.value || "");
    if (updateHash && location.hash !== "#" + selected[2]) history.pushState(null, "", "#" + selected[2]);

    try {
      const response = await fetch("content/parts/" + encodeURIComponent(selected[2]), { cache: "no-cache" });
      if (!response.ok) throw new Error("HTTP " + response.status);
      const markdown = await response.text();
      if (currentRequest !== requestNumber) return;
      if (!window.marked?.parse || !window.DOMPurify?.sanitize) {
        throw new Error("Documentation renderer failed to load.");
      }
      const html = window.marked.parse(markdown, { gfm: true, breaks: false });
      content.innerHTML = window.DOMPurify.sanitize(html, {
        USE_PROFILES: { html: true },
        ADD_ATTR: ["target", "rel"]
      });
      content.querySelectorAll("a").forEach(anchor => {
        const href = anchor.getAttribute("href") || "";
        if (/^https?:\/\//i.test(href)) {
          anchor.target = "_blank";
          anchor.rel = "noopener noreferrer";
        } else if (href.startsWith("docs/parts/")) {
          anchor.href = "content/parts/" + href.split("/").pop();
        }
      });
      // Turn every fenced code block into a MacBook-style code window.
      content.querySelectorAll("pre").forEach((pre, index) => {
        const code = pre.querySelector("code");
        if (!code || pre.parentElement?.classList.contains("code-window")) return;

        if (window.hljs?.highlightElement) {
          window.hljs.highlightElement(code);
        }

        const languageClass = [...code.classList].find(name => name.startsWith("language-") || name.startsWith("lang-"));
        const language = languageClass ? languageClass.replace(/^(language-|lang-)/, "") : "CODE";
        const label = language.toUpperCase();
        const shell = document.createElement("section");
        shell.className = "code-window";

        const header = document.createElement("div");
        header.className = "code-window-bar";

        const traffic = document.createElement("div");
        traffic.className = "code-traffic";
        traffic.setAttribute("aria-hidden", "true");
        ["red", "yellow", "green"].forEach(color => {
          const dot = document.createElement("span");
          dot.className = "code-dot " + color;
          traffic.append(dot);
        });

        const filename = document.createElement("span");
        filename.className = "code-filename";
        filename.textContent = "javser-" + String(index + 1).padStart(2, "0") + "." + (language === "RUST" ? "rs" : language.toLowerCase());

        const languageTag = document.createElement("span");
        languageTag.className = "code-language";
        languageTag.textContent = label;

        const copy = document.createElement("button");
        copy.className = "code-copy";
        copy.type = "button";
        copy.textContent = "Copy";
        copy.setAttribute("aria-label", "Copy code");
        copy.addEventListener("click", async () => {
          const value = code.innerText;
          try {
            await navigator.clipboard.writeText(value);
          } catch {
            const temporary = document.createElement("textarea");
            temporary.value = value;
            temporary.style.position = "fixed";
            temporary.style.opacity = "0";
            document.body.append(temporary);
            temporary.select();
            document.execCommand("copy");
            temporary.remove();
          }
          copy.textContent = "Copied!";
          window.setTimeout(() => { copy.textContent = "Copy"; }, 1400);
        });

        header.append(traffic, filename, languageTag, copy);
        shell.append(header);
        pre.replaceWith(shell);
        shell.append(pre);
      });
      content.querySelectorAll("img").forEach(img => {
        img.loading = "lazy";
        img.decoding = "async";
      });
    } catch (error) {
      if (currentRequest !== requestNumber) return;
      console.error("Javser docs:", error);
      content.innerHTML = "";
      const message = document.createElement("p");
      message.className = "empty";
      message.textContent = "This guide could not be loaded. Check your connection and try again.";
      const retry = document.createElement("button");
      retry.className = "button secondary";
      retry.type = "button";
      retry.textContent = "Try again";
      retry.addEventListener("click", () => loadDoc(selected));
      content.append(message, retry);
    }
  }

  input?.addEventListener("input", event => renderList(event.target.value));
  window.addEventListener("hashchange", () => loadDoc());
  window.addEventListener("popstate", () => loadDoc());
  renderList();
  loadDoc();
}
