---
name: frontend-polish
description: >-
  High-craft UI/UX design polish for web apps covering visual hierarchy,
  typography, color contrast (WCAG AA), spacing rhythm, responsive layouts,
  focus/keyboard accessibility, and loading/empty/error states. Use when
  designing or refining frontend pages and components.
---

# frontend-polish

Replace generic boilerplate templates with deliberate hierarchy, legible contrast, and complete interactive states.

## Workflow

1. **Establish a tight design system (before styling):**
   - Pick **1 display + 1 body + 1 mono** pairing, a strict 4/8px spacing scale, and semantic color tokens (`bg`, `surface`, `border`, `text`, `muted`, `accent`, `danger`).
   - Guarantee contrast **≥ 4.5:1** for body copy and **≥ 3:1** for large text/UI controls (WCAG 2.2 AA).
2. **Verify responsive & state completeness:**
   - Test narrow mobile (`375px`), tablet (`768px`), and desktop (`1280px+`) for overflow, clipped headers, or tiny tap targets (`≥ 44px`).
   - Implement **all 4 states** on async views: loading skeleton, empty state with clear action, inline error with retry, and populated view.
3. **Audit accessibility & motion:**
   - Semantic landmarks (`<header>`, `<nav>`, `<main>`, `<footer>`), visible `:focus-visible` rings, keyboard navigation, and `prefers-reduced-motion` support.
   - Avoid nested card clutter, gratuitous drop shadows, low-contrast grey-on-grey text, and layout shift (`CLS`).
4. **Check live rendered output:** Capture viewport screenshots and confirm zero console errors, broken assets, or overlapping labels.

## Validation

Confirm keyboard Tab order, contrast ratio check, responsive viewport layout, and zero console/runtime errors before finishing.
