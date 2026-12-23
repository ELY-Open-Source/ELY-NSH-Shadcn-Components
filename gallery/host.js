/** The page's side of the gallery: the way home, and what an embedding page asks for with `stage.set({ page: "0113" })`. */
export async function createHost(player) {
  // Kept for the app to read as it starts: events sent before it listens are lost.
  const asked = {};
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
    post(name) {
      if (name !== "home") throw new Error(`no host function ${name}`);
      location.assign("/");
    },
  };
}
