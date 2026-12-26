import { createCard } from "./card.js";
import { loadArticles, matches, paginate } from "./data.js";
import { setFilterMenuOpen, setTagSelected } from "./filters.js";
import { pageUrl, updateLink } from "./pagination.js";

const section = document.querySelector("[data-articles]");
const grid = section.querySelector("[data-articles-grid]");
const empty = section.querySelector("[data-articles-empty]");
const previousLink = section.querySelector("[data-page-previous]");
const nextLink = section.querySelector("[data-page-next]");
const currentPage = section.querySelector("[data-page-current]");
const searchInput = section.querySelector(".rustlanges-input-search input");
const filterButton = section.querySelector(".rustlanges-input-search__filter > button");
const filterMenu = section.querySelector(".rustlanges-input-search-backdrop__content");
const filterOptions = section.querySelectorAll(".rustlanges-input-search-backdrop__list button");

let articles = null;
let page = Number(section.dataset.page);
let query = "";
const activeTags = new Set();

history.replaceState({ page }, "");

const isSearching = () => query !== "" || activeTags.size > 0;

const render = () => {
  const results = articles.filter((article) => {
    if (isSearching()) {
      return matches(article, query, activeTags);
    }
    return !article.highlighted;
  });
  const pages = paginate(results);
  page = Math.min(Math.max(page, 1), Math.max(pages.length, 1));

  const cards = [];
  for (const [index, article] of (pages[page - 1] ?? []).entries()) {
    const cover = index === 1;
    cards.push(createCard(article, cover));
  }
  grid.replaceChildren(...cards);
  empty.classList.toggle("hidden", pages.length > 0);
  currentPage.textContent = page;
  updateLink(previousLink, page - 1, pages.length);
  updateLink(nextLink, page + 1, pages.length);
};

const goToPage = async (event, pageNumber) => {
  event.preventDefault();
  try {
    articles = await loadArticles();
  } catch (error) {
    console.error("we can't load the json", error);
    location.href = pageUrl(pageNumber);
    return;
  }

  page = pageNumber;
  render();
  if (!isSearching()) {
    history.pushState({ page }, "", pageUrl(page));
  }
  section.scrollIntoView({ behavior: "smooth" });
};

const search = async () => {
  try {
    articles = await loadArticles();
  } catch (error) {
    console.error("articles.json could not be loaded", error);
    return;
  }

  page = 1;
  render();
  if (!isSearching()) {
    history.replaceState({ page }, "", pageUrl(page));
  }
};

previousLink.addEventListener("click", (event) => goToPage(event, page - 1));
nextLink.addEventListener("click", (event) => goToPage(event, page + 1));

window.addEventListener("popstate", (event) => {
  if (articles === null || isSearching() || event.state === null) {
    return;
  }

  page = event.state.page;
  render();
});

searchInput.addEventListener("input", () => {
  query = searchInput.value.trim();
  search();
});
searchInput.addEventListener("click", () => setFilterMenuOpen(filterMenu, filterButton, false));

filterButton.addEventListener("click", () => {
  const open = filterButton.getAttribute("aria-expanded") !== "true";
  setFilterMenuOpen(filterMenu, filterButton, open);
});

for (const option of filterOptions) {
  option.addEventListener("click", () => {
    const tag = option.textContent.trim();
    const selected = !activeTags.has(tag);

    if (selected) {
      activeTags.add(tag);
    } else {
      activeTags.delete(tag);
    }

    setTagSelected(option, selected);
    search();
  });
}

document.addEventListener("keydown", (event) => {
  if (event.key === "Escape") {
    setFilterMenuOpen(filterMenu, filterButton, false);
  }
});
