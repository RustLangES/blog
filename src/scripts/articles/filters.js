export const setFilterMenuOpen = (filterMenu, filterButton, open) => {
  filterMenu.classList.toggle("rustlanges-input-search-backdrop__content--open", open);
  filterMenu.classList.toggle("rustlanges-input-search-backdrop__content--closed", !open);
  filterButton.setAttribute("aria-expanded", String(open));
};

export const setTagSelected = (option, selected) => {
  option.setAttribute("aria-pressed", String(selected));
  option.firstElementChild.classList.toggle("rustlanges-tag--selected", selected);
  option.firstElementChild.classList.toggle("rustlanges-tag--default", !selected);
};
