export const pageUrl = (pageNumber) => (pageNumber === 1 ? "/" : `/pages/${pageNumber}.html`);

export const updateLink = (link, pageNumber, totalPages) => {
  if (pageNumber >= 1 && pageNumber <= totalPages) {
    link.href = pageUrl(pageNumber);
    link.removeAttribute("aria-disabled");
  } else {
    
    link.removeAttribute("href");
    link.setAttribute("aria-disabled", "true");
  }
};
