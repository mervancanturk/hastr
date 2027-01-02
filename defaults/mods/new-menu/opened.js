// The terminals a person can put on the board, grouped as they see them:
// each space of the shown yayla, its tabs, and the terminal panes in each.
// Mod panes have no terminal and are left out. (Tested in scripts/board.test.ts.)

export function openedTerminals(spaces, panes) {
  const out = [];
  for (const space of spaces ?? []) {
    const rows = [];
    for (const tab of space.tabs ?? []) {
      for (const pane of panes ?? []) {
        if (pane.tab !== tab.id || !pane.terminal || pane.guest) continue;
        const name = pane.name || pane.program?.name || pane.title || pane.terminal;
        rows.push({ terminal: pane.terminal, label: name, tab: tab.name || tab.id, space: space.name });
      }
    }
    if (rows.length) out.push({ space: space.name, id: space.id, rows });
  }
  return out;
}
