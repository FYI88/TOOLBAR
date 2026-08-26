# Gates: Timer Redesign (reference-faithful)

## Timer UI redesign
- [x] Config panel card with code-style section labels (`// Quick presets`, `// Custom time`, `Timer label (optional)`)
  - EVIDENCE: `.toolkit-timer-config` + `.toolkit-timer-section-label` (monospace, uppercase); `.toolkit-timer` grid wraps config + display panel
- [x] Quick presets grid (3-col): 5 min / 10 min / 15 min / Pomodoro / 30 min / 1 hour, saved presets with hover × remove, active state
  - EVIDENCE: `.toolkit-timer-presets { grid-template-columns: repeat(3, 1fr) }`, removed preset shows `toolkit-preset-remove` with `X size={10}`
- [x] Custom time: HOURS / MINUTES / SECONDS labeled inputs + Apply button committing via `commitCustom()`
- [x] Timer label input (optional) wired to badge on display panel; badge falls back to "Focus timer"
  - EVIDENCE: `labelInputRef` + `editingLabel()` (pencil button focuses/scrolls to label)
- [x] Auto-repeat cycle checkbox + cycle limit input (∞ placeholder), cycle badge shown next to title
  - EVIDENCE: `autoRepeat` + `maxCycles` state; `.toolkit-timer-cycle-badge` renders `Cycle {n}/{max}`
- [x] Chrome actions: Star "Save preset" + Sparkles "Zen focus" toggle
  - EVIDENCE: `.toolkit-timer-chrome-actions`, `savePreset()`, `zenMode` state
- [x] Display panel: title badge with amber dot, big 42px glowing digits (tab-nums), centered progress bar, accent bottom line, scanline overlay
  - EVIDENCE: `.toolkit-timer-display-panel::before` (bottom accent gradient), `::after` (repeating-linear-gradient scanlines), `.toolkit-timer-digits` text-shadow glow
- [x] Subtasks: add via Enter or plus button, check-off, remove on hover, persisted to localStorage
  - EVIDENCE: `STORED_SUBTASKS_KEY`, `addSubtask/toggleSubtask/removeSubtask`, `.toolkit-timer-subtask-list`
- [x] Action row: Start/Pause primary (Play/Pause icons), Edit label, Reset, Clear session (trash resets label + subtasks + timer)
  - EVIDENCE: `.toolkit-timer-actions` grid `minmax(0,1fr) repeat(3, 32px)`, `clearSession()`
- [x] Zen mode: hides config, enlarges digits to 56px, Exit zen chip appears in display head
  - EVIDENCE: `.toolkit-timer.is-zen .toolkit-timer-config { display:none }`, `is-zen .toolkit-timer-digits { font-size:56px }`
- [x] CHECK: `npx tsc --noEmit` — EXPECT: exit 0 — PASSED
- [x] CHECK: `npx eslint src/` — EXPECT: exit 0 — PASSED

## Summary: 12/12 gates passed