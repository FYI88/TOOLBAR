# ADR 0001: Apps launcher section

Date: 2026-08-23
Status: Accepted

## Context

The user wants Todobar to replace a cluttered Windows desktop: no desktop
icons, with quick app launching from the edge panel instead.

## Decisions

1. **New "Apps" rail section** — separate from Links (Links = web, Apps =
   programs).
2. **Adding apps**: primary flow is a Start Menu scan (both machine-wide
   `ProgramData` and per-user `%AppData%` Programs folders, deduped by name)
   surfaced behind an "+ Add apps" sheet with a search filter; a file-picker
   fallback accepts `.exe` / `.lnk` paths for portable apps not in the Start
   Menu.
3. **Grid shows only pinned apps** — never the full installed list.
4. **Real icons**, extracted once via a native command (PowerShell
   `ExtractAssociatedIcon`, 32px source rendered at display size) and cached as
   data URLs in local storage; letter-badge fallback when extraction fails.
5. **Ordering**: newest pin first, with drag-to-reorder override in v1.
6. **Launch behavior**: panel stays open after launching an app; launches go
   through the existing native open channel (ShellExecute semantics, UAC
   prompts handled by Windows for elevated shortcuts).

## Non-goals (v1)

- Folders/groups inside the grid.
- Web links, files, or system actions (sleep/restart) in the grid.
- Usage-based auto-sorting.

## Consequences

- App list storage stays tiny (paths + small icon data URLs), so browser
  local storage remains acceptable for this feature.
- Icon cache invalidation is ignored until icons look stale; re-extracting is
  cheap and user-triggered by unpin/repin.
