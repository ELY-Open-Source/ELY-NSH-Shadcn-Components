/** The page's side of the gallery: what its address asks for, and what an embedding page changes through `window.stage`. */
export async function createHost(player) {
  const query = new URLSearchParams(location.search);
  const asked = { bare: query.has("bare"), page: location.hash.slice(1), theme: query.get("theme"), scheme: query.get("scheme") };
  window.stage = {
    set(change) {
      Object.assign(asked, change);
      player.hostEvent("stage", asked);
    },
  };
  return {
    call(name) {
      if (name !== "stage") throw new Error(`no host function ${name}`);
      return asked;
    },
  };
}
