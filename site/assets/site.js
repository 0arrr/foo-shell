// Mejoras opcionales: la página funciona igual sin JavaScript.
(function () {
  var body = document.body;
  var menu = document.getElementById("menu");
  if (menu) {
    menu.addEventListener("click", function () {
      var abierto = body.classList.toggle("menu-abierto");
      menu.setAttribute("aria-expanded", abierto ? "true" : "false");
    });
    document.getElementById("nav").addEventListener("click", function (e) {
      if (e.target.tagName === "A") { body.classList.remove("menu-abierto"); menu.setAttribute("aria-expanded", "false"); }
    });
  }
  // Las tablas anchas se desplazan sin romper la página.
  document.querySelectorAll("article table").forEach(function (t) {
    var w = document.createElement("div"); w.className = "tabla"; t.parentNode.insertBefore(w, t); w.appendChild(t);
  });
  // Un botón para copiar cada bloque de código.
  document.querySelectorAll("article pre").forEach(function (pre) {
    var b = document.createElement("button"); b.className = "copiar"; b.type = "button"; b.textContent = "Copiar";
    b.addEventListener("click", function () {
      var texto = pre.querySelector("code") ? pre.querySelector("code").innerText : pre.innerText;
      if (!navigator.clipboard) { return; }
      navigator.clipboard.writeText(texto).then(function () {
        b.textContent = "¡Copiado!"; setTimeout(function () { b.textContent = "Copiar"; }, 1400);
      });
    });
    pre.appendChild(b);
  });
})();
