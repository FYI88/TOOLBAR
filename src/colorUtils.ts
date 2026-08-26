/**
 * Pure color utility functions — zero dependencies, zero React.
 * Every function is testable by calling it with input and checking output.
 */
export type RGB = { r: number; g: number; b: number }
export type HSL = { h: number; s: number; l: number }

/** Parse a hex string (with or without #, 3- or 6-digit) into RGB. */
export function parseHex(raw: string): RGB | null {
  const hex = raw.replace(/^#/, '')

  if (!/^[0-9a-fA-F]+$/.test(hex)) {
    return null
  }

  let r: number, g: number, b: number

  if (hex.length === 3) {
    r = Number.parseInt(hex[0] + hex[0], 16)
    g = Number.parseInt(hex[1] + hex[1], 16)
    b = Number.parseInt(hex[2] + hex[2], 16)
  } else if (hex.length === 6) {
    r = Number.parseInt(hex.slice(0, 2), 16)
    g = Number.parseInt(hex.slice(2, 4), 16)
    b = Number.parseInt(hex.slice(4, 6), 16)
  } else {
    return null
  }

  return { r, g, b }
}

/** Convert RGB to a hex string (always 6-digit, lowercase). */
export function toHex(rgb: RGB): string {
  const hex =
    ((1 << 24) + (rgb.r << 16) + (rgb.g << 8) + rgb.b).toString(16).slice(1)
  return `#${hex}`
}

/** Convert hex to RGB. Returns null on invalid input. */
export function hexToRgb(hex: string): RGB | null {
  return parseHex(hex)
}

/** Convert hex to an rgb() CSS string. */
export function hexToRgbString(hex: string): string | null {
  const rgb = parseHex(hex)
  return rgb ? `rgb(${rgb.r}, ${rgb.g}, ${rgb.b})` : null
}

/** Convert hex to HSL. Returns null on invalid input. */
export function hexToHsl(hex: string): HSL | null {
  const rgb = parseHex(hex)
  if (!rgb) return null

  const r = rgb.r / 255
  const g = rgb.g / 255
  const b = rgb.b / 255

  const max = Math.max(r, g, b)
  const min = Math.min(r, g, b)
  const delta = max - min

  let h = 0
  if (delta !== 0) {
    if (max === r) h = ((g - b) / delta) % 6
    else if (max === g) h = (b - r) / delta + 2
    else h = (r - g) / delta + 4
  }
  h = Math.round(h * 60)
  if (h < 0) h += 360

  const l = (max + min) / 2
  const s = delta === 0 ? 0 : delta / (1 - Math.abs(2 * l - 1))

  return {
    h,
    s: Math.round(s * 100),
    l: Math.round(l * 100),
  }
}

/** Convert hex to an hsl() CSS string. */
export function hexToHslString(hex: string): string | null {
  const hsl = hexToHsl(hex)
  return hsl ? `hsl(${hsl.h}, ${hsl.s}%, ${hsl.l}%)` : null
}

/** Relative luminance per WCAG 2.1. */
export function luminance(rgb: RGB): number {
  const toLinear = (c: number) => {
    const s = c / 255
    return s <= 0.04045 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4
  }
  return 0.2126 * toLinear(rgb.r) + 0.7152 * toLinear(rgb.g) + 0.0722 * toLinear(rgb.b)
}

/** Contrast ratio between two luminances (WCAG 2.1). */
export function contrastRatio(l1: number, l2: number): number {
  const lighter = Math.max(l1, l2)
  const darker = Math.min(l1, l2)
  return (lighter + 0.05) / (darker + 0.05)
}

/** Best readable text color for a given hex background — black or white. */
export function textOn(hex: string): '#000000' | '#ffffff' {
  const rgb = parseHex(hex)
  if (!rgb) return '#000000'

  const bgLum = luminance(rgb)
  const whiteContrast = contrastRatio(1, bgLum)
  const blackContrast = contrastRatio(0, bgLum)

  return whiteContrast >= blackContrast ? '#ffffff' : '#000000'
}

const RECENT_COLORS_KEY = 'todobar.colors.recent.v1'
const RECENT_COLORS_MAX = 8

/** Load recently used colors from localStorage. */
export function loadRecentColors(): string[] {
  try {
    const raw = window.localStorage.getItem(RECENT_COLORS_KEY)
    if (!raw) return []
    const parsed = JSON.parse(raw) as string[]
    return Array.isArray(parsed)
      ? parsed
          .filter((c) => typeof c === 'string' && /^#[0-9a-fA-F]{6}$/.test(c))
          .slice(0, RECENT_COLORS_MAX)
      : []
  } catch {
    return []
  }
}

/** Save a color to recent list, deduping and capping at RECENT_COLORS_MAX. */
export function saveRecentColor(hex: string): string[] {
  const normalized = hex.toLowerCase()
  const current = loadRecentColors()
  const next = [normalized, ...current.filter((c) => c !== normalized)].slice(
    0,
    RECENT_COLORS_MAX,
  )
  try {
    window.localStorage.setItem(RECENT_COLORS_KEY, JSON.stringify(next))
  } catch {
    // Best-effort persistence.
  }
  return next
}

/** Clear all recent colors. */
export function clearRecentColors(): void {
  try {
    window.localStorage.removeItem(RECENT_COLORS_KEY)
  } catch {
    // Best-effort.
  }
}