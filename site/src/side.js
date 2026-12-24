// The side to show, set before anything is drawn and turned before the page's script is there; where nothing can be stored it lasts as long as the page.
{
  const root = document.documentElement;
  let kept = null;
  try {
    kept = localStorage.getItem("scheme");
  } catch (error) {
    console.warn(error);
  }
  if (kept !== "light" && kept !== "dark") kept = matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light";
  root.dataset.scheme = kept;
  document.addEventListener("click", ({ target }) => {
    if (!target.closest("#scheme")) return;
    root.dataset.scheme = root.dataset.scheme === "dark" ? "light" : "dark";
    try {
      localStorage.setItem("scheme", root.dataset.scheme);
    } catch (error) {
      console.warn(error);
    }
  });
}
