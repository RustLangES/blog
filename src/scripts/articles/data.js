let articles = null;

export const loadArticles = async () => {
  if (articles === null) {
    const response = await fetch("/articles.json");
    articles = await response.json();
  }
  return articles;
};

export const matches = (article, query, activeTags) => {
  const hasTag = activeTags.size === 0 || article.tags.some((tag) => activeTags.has(tag));
  const text = [article.title, article.description, ...article.tags].join(" ");
  return hasTag && text.includes(query);
};

export const paginate = (results) => {
  const pages = [];
  for (let start = 0; start < results.length; start += 5) {
    pages.push(results.slice(start, start + 5));
  }
  return pages;
};
