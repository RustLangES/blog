const template = document.querySelector("[data-article-template]");

const tagLink = (tag) => `/tags/${tag.toLowerCase().replaceAll(" ", "-")}.html`;

export const createCard = (article, cover) => {
  const card = template.content.firstElementChild.cloneNode(true);

  let titleText = article.title;
  if (article.number !== null) {
    titleText = article.title.replace(` #${article.number}`, "");
  }

  const title = card.querySelector("[data-card-title]");
  title.href = `/articles/${article.slug}.html`;
  title.textContent = titleText;

  const image = card.querySelector("[data-card-image]");
  if (cover) {
    image.src = article.thumbnail;
    image.alt = `Portada de ${titleText}`;
  } else {
    image.remove();
    card.classList.remove("lg:row-span-2");
  }

  const date = card.querySelector("[data-card-date]");
  date.dateTime = article.date;
  date.textContent = article.date_string;

  const number = card.querySelector("[data-card-number]");
  if (article.number === null) {
    number.remove();
  } else {
    number.textContent = `#${article.number}`;
  }

  card.querySelector("[data-card-description]").textContent = article.description;

  const tags = card.querySelector("[data-card-tags]");
  const tagTemplate = tags.firstElementChild;
  tagTemplate.remove();
  for (const tag of article.tags) {
    const item = tagTemplate.cloneNode(true);
    const link = item.querySelector("a");
    link.href = tagLink(tag);
    link.firstElementChild.textContent = tag;
    tags.append(item);
  }

  return card;
};
