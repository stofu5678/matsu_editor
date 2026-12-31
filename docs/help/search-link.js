// Adds two links to the menu bar of every page: the search, and the same page in the other language (ADR-0031,
// ADR-0037). `additional-js` of book.toml loads it, in the Japanese and in the English book.
//
// Over http(s) (GitHub Pages) the search is find.html, the Pagefind search page. As a file (the help that comes
// with the program) Pagefind cannot read its index, so it is search.html, the one-page version for Ctrl+F.
(function () {
  var buttons = document.querySelector(".right-buttons");
  if (!buttons) {
    return;
  }
  var english = document.documentElement.lang === "en";
  // Before the first button of mdBook, in the order of the calls.
  var first = buttons.firstChild;
  function add(href, text, title) {
    var link = document.createElement("a");
    link.href = href;
    link.title = title;
    link.setAttribute("aria-label", title);
    link.className = "menu-title";
    link.style.cssText = "padding: 0 8px; text-decoration: none; font-size: 1.6rem;";
    link.textContent = text;
    buttons.insertBefore(link, first);
    return link;
  }

  var web = location.protocol === "http:" || location.protocol === "https:";
  var root = typeof path_to_root === "string" ? path_to_root : "";
  add(
    root + (web ? "find.html" : "search.html"),
    english ? "Search" : "検索",
    english ? "Search the help" : "ヘルプを検索"
  );

  // The English book is the folder en/ of the Japanese one, and its files have the same names. The page that
  // GitHub Pages shows for an address that does not exist (404.html, the one with <base>) has no counterpart.
  if (document.querySelector("base")) {
    return;
  }
  var book = new URL(root || ".", location.href).href;
  var page = location.href.replace(/[?#].*$/, "").slice(book.length);
  var other = add(
    book + (english ? "../" : "en/") + page,
    english ? "日本語" : "English",
    english ? "このページを日本語で読む" : "Read this page in English"
  );
  other.lang = other.hreflang = english ? "ja" : "en";
})();
