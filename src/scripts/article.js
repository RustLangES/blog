(() => {
  const root = document.documentElement;

  const copyLink = async (button) => {
    try {
      await navigator.clipboard.writeText(location.href);
    } catch (error) {
      console.error("we can't copy the link because idk", error);
      return;
    }
  };

  for (const button of document.querySelectorAll("[data-copy-link]")) {
    button.addEventListener("click", () => copyLink(button));
  }

  const giscusTheme = () => (root.dataset.theme === "dark" ? "dark" : "light");

  const giscus = document.createElement("script");
  giscus.src = "https://giscus.app/client.js";
  giscus.async = true;
  giscus.crossOrigin = "anonymous";
  const config = {
    repo: "RustLangES/blog",
    repoId: "R_kgDOKUmlrg",
    category: "Comentarios de Artículos",
    categoryId: "DIC_kwDOKUmlrs4CbcBv",
    mapping: "title",
    strict: "0",
    reactionsEnabled: "1",
    emitMetadata: "0",
    inputPosition: "bottom",
    theme: giscusTheme(),
    lang: "es",
  };
  for (const [key, value] of Object.entries(config)) {
    giscus.dataset[key] = value;
  }
  document.querySelector("[data-giscus]").append(giscus);

})();
