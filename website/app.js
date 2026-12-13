const PARTS = [
["Part 02","Operators","part-02-operators.md"],["Part 03","Conditions","part-03-conditions.md"],["Part 04","Loops","part-04-loops.md"],["Part 05","Functions","part-05-functions.md"],["Part 06","Data Structures","part-06-data-structures.md"],["Part 07","Error Handling","part-07-error-handling.md"],["Part 08","Runtime","part-08-runtime.md"],["Part 09","Parser & AST","part-09-parser-ast.md"],["Part 10","Direct AST Interpreter","part-10-direct-ast-interpreter.md"],["Part 11","Static Type System","part-11-type-system.md"],["Part 12","Modules & Imports","part-12-modules-and-imports.md"],["Part 13","HTTP Server","part-13-backend-api-http-server.md"],["Part 14","Database & SQL","part-14-database-sql.md"],["Part 15","Middleware & Authentication","part-15-middleware-authentication.md"],["Part 16","Built-in Functions","part-16-built-in-functions.md"],["Part 17","Async & Await","part-17-async-await.md"],["Part 18","Standard Library","part-18-standard-library.md"],["Part 19","Package Manager","part-19-package-manager.md"],["Part 20","Testing Framework","part-20-testing-framework.md"],["Part 21","Debugger","part-21-debugger.md"],["Part 22","HTTP Client","part-22-http-client.md"],["Part 23","Async HTTP","part-23-async-http.md"],["Part 24","Source-level Database","part-24-source-database.md"],["Part 25","WebSocket","part-25-websocket.md"],["Part 26","Security","part-26-security.md"],["Part 27","Logging & Monitoring","part-27-logging-monitoring.md"],["Part 28","Configuration","part-28-configuration-management.md"],["Part 29","Rate Limiting","part-29-rate-limiting.md"]
];
const list = document.querySelector("#part-list");
if (list) {
 const input = document.querySelector("#doc-search");
 const content = document.querySelector("#doc-content");
 const title = document.querySelector("#doc-title");
 const renderList = (filter="") => {
  list.innerHTML = "";
  PARTS.filter(p => (p[0]+" "+p[1]).toLowerCase().includes(filter.toLowerCase())).forEach(p => {
   const a=document.createElement("a"); a.className="doc-link"; a.href="#"+p[2]; a.textContent=p[0]+" · "+p[1];
   a.addEventListener("click",()=>loadDoc(p)); list.append(a);
  });
 };
 async function loadDoc(part) {
  if (!part) part=PARTS.find(p=>p[2]===decodeURIComponent(location.hash.slice(1)))||PARTS[0];
  location.hash=part[2]; title.textContent=part[0]+" / "+part[1]; content.innerHTML='<p class="loading">Loading documentation…</p>';
  list.querySelectorAll("a").forEach(a=>a.classList.toggle("active",a.textContent===part[0]+" · "+part[1]));
  try {
   const res=await fetch("content/parts/"+part[2]); if(!res.ok) throw new Error("Could not load this guide.");
   const md=await res.text();
   const html=marked.parse(md,{gfm:true,breaks:false});
   content.innerHTML=DOMPurify.sanitize(html);
   content.querySelectorAll("pre code").forEach(el=>hljs.highlightElement(el));
   content.querySelectorAll('a[href^="docs/parts/"]').forEach(a=>a.href="content/parts/"+a.getAttribute("href").split("/").pop());
  } catch(e){content.innerHTML='<p class="empty">This guide could not be loaded. Please try again.</p>';}
 }
 input?.addEventListener("input",e=>renderList(e.target.value));
 renderList(); loadDoc();
}
