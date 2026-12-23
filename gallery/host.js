/** The page's side of the gallery: the way home, what an embedding page asks for with `stage.set({ page: "0113" })`, and what it hears as the event `report`. */
export async function createHost(player) {
  // Kept for the app to read as it starts: events sent before it listens are lost, and in a frame it has no address of its own.
  const asked = { href: globalThis.location?.href };
  globalThis.stage = {
    set(change) {
      Object.assign(asked, change);
      player.hostEvent("stage", change);
    },
  };
  return {
    call(name) {
      if (name !== "stage") throw new Error(`no host function ${name}`);
      return asked;
    },
    post(name, detail) {
      if (name === "home") location.assign("/");
      else if (name === "report") dispatchEvent(new CustomEvent("report", { detail }));
      else throw new Error(`no host function ${name}`);
    },
  };
}
