/** The page's side of the gallery: what its address asks for, and what an embedding page sends through `window.stage`. */
export async function createHost(player) {
  const query = new URLSearchParams(location.search);
  const asked = { bare: query.has("bare"), page: location.hash.slice(1) };
  window.stage = { send: (event, payload) => player.hostEvent(event, payload) };
  return {
    call(name) {
      if (name !== "stage") throw new Error(`no host function ${name}`);
      return asked;
    },
  };
}
