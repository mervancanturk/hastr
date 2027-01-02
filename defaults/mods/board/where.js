// Pure helpers of the board's title bar (tested in scripts/board.test.ts).

// Where a terminal lives: its space and tab, for the bar's second line.
export function whereIs(terminal, spaces, all) {
  const pane = all.find((p) => p.terminal === terminal && !p.guest);
  if (!pane) return null;
  const space = spaces.find((s) => (s.tabs ?? []).some((c) => c.id === pane.tab));
  const tab = space?.tabs.find((c) => c.id === pane.tab);
  return { pane, space, tab };
}

// Go to the terminal's own tab, in its own yayla first when that isn't the shown one.
export function goTo(terminal, spaces, all, yaylaList, runner) {
  const at = whereIs(terminal, spaces, all);
  if (!at?.tab) return false;
  const shown = yaylaList.find((y) => y.current)?.id;
  const home = (at.space?.yaylas ?? [])[0];
  if (home && home !== shown && !(at.space.yaylas ?? []).includes(shown)) runner("yayla.select", { id: home });
  runner("tab.select", { id: at.tab.id });
  return true;
}
