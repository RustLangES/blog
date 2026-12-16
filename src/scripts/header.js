(() => {
  const root = document.documentElement;
  const header = document.querySelector("[data-header]");

  for (const button of document.querySelectorAll("[data-theme-toggle]")) {
    button.addEventListener("click", () => {
      const theme = root.dataset.theme === "dark" ? "light" : "dark";
      root.dataset.theme = theme;
      try {
        localStorage.setItem("theme", theme);
      } catch {
        console.error("wtf use a browser bro");
      }
    });
  }

  const setMenuOpen = (open) => {
    header.toggleAttribute("data-menu-open", open);

    for (const button of header.querySelectorAll("[data-menu-toggle]")) {
      button.setAttribute("aria-expanded", String(open));
    }

  };

  for (const element of header.querySelectorAll("[data-menu-toggle]")) {
    element.addEventListener("click", () => setMenuOpen(!header.hasAttribute("data-menu-open")));
  }

  for (const element of header.querySelectorAll("[data-menu-close]")) {
    element.addEventListener("click", () => setMenuOpen(false));
  }
})();
