# DESIGN.md: AI Multi Agent

> Reading this as: multi-AI messaging workspace for Windows desktop and Android phone users, supporting five selectable messenger interface skins (Default, WhatsApp, Telegram, LINE, BBM) across Light and Dark themes, dial ENERGY 1 / RHYTHM 2 / MOTION 1.

Dial: ENERGY 1 / RHYTHM 2 / MOTION 1

## 1. Product Identity and Owner Direction

- **Product:** AI Multi Agent (Tauri v2 cross-platform desktop and Android app for managing multiple AI accounts, 1-on-1 direct chats, and multi-AI group collaboration).
- **Owner Direction (R-30 / R-37):** The product owner explicitly requested selectable **WhatsApp**, **Telegram**, **LINE**, and **BBM** interface skins alongside the **Default** workspace skin, configurable from App Settings and automatically adapting to Light, Dark, and System themes. Because these messenger skins are explicit owner direction, every screen (navigation rail, chat list, direct chat, group chat, mobile bottom bar, modals, and settings) inherits the active skin coherently while enforcing every antislop Hard Gate, accessibility, and contrast rule.
- **Core Goal:** Conversation legibility first. Chrome recedes; messages, speaker identity, workflow stages, and primary send/stop actions remain unmistakable at a glance on both 390px phones and 1280px+ desktops.

## 2. Three Dials and Liveliness Levers

- **ENERGY 1 (Calm):** Users read long AI responses and switch between multiple agents for hours. Surfaces stay steady and quiet without decorative noise or marketing chrome.
- **RHYTHM 2 (Structured with clear breaks):** Three distinct spatial layers on desktop (compact icon rail, scannable chat list, generous conversation stage) and focused full-screen stages with persistent bottom tab navigation on Android.
- **MOTION 1 (Functional feedback only):** Hover, press, drawer open/close, and focus transitions stay quick (120 to 180ms). No decorative infinite pulses or bouncing animations. Full `@media (prefers-reduced-motion: reduce)` disablement.
- **One Focal Point per Screen:** Active conversation messages in chat views; scannable conversation rows in list views; grouped appearance controls in Settings.
- **One Deliberate Accent per Skin:** Each skin uses one calibrated accent color reserved for primary actions (Send, active nav tab, active filter chip, focus ring).
- **Identity Motif:** Distinct per-skin messenger signature (WhatsApp emerald + asymmetric top tails + blue double ticks; Telegram sky-cobalt + bottom tails + sage/midnight canvas; LINE fresh green + sky canvas + outside read/time metadata; BBM cobalt header bar + rounded-square 8px avatars + `[R]`/`[D]` status badges; Default precision cobalt + neutral slate).

## 3. Verified Color Palettes (WCAG AA >= 4.5:1 Normal Text, >= 3:1 UI)

Every text and primary button pairing below was measured with `contrast-check.py` (WCAG 2.x formula) and verified to pass `>= 4.5:1` for normal text:

### Default Workspace
- **Light:** `--list-bg #ffffff`, `--stage-bg #f7f9fc`, `--rail-bg #f2f5fa`, `--text-main #111827` (17.74:1), `--text-sub #475569` (7.58:1 on white, 6.93:1 on rail), `--text-muted #5b687c` (5.65:1 on white, 5.36:1 on stage), `--primary #005cc8` with `#ffffff` (6.24:1), `--danger #c81e1e` with `#ffffff` (5.74:1), `--online #047857` with `#ffffff` (5.48:1).
- **Dark:** `--list-bg #151b28`, `--stage-bg #0f141f`, `--rail-bg #111622`, `--text-main #f1f5f9` (15.72:1), `--text-sub #a8b5c8` (8.29:1), `--text-muted #8b9bb2` (6.09:1 on list, 6.52:1 on stage), `--primary #2563eb` with `#ffffff` (5.17:1), `--danger #c81e1e` with `#ffffff` (5.74:1).

### Skin 1: WhatsApp
- **Light:** Chrome `#f0f2f5`, canvas `#efeae2` (solid warm sand, no dot grid per R-07), AI bubble `#ffffff` with `#111b21` (17.46:1), user bubble `#d9fdd3` with `#111b21` (15.75:1), secondary `#4b5c66` (6.20:1 on chrome), muted `#54656f` (6.06:1 on white), accent `#007a62` with `#ffffff` (5.30:1).
- **Dark:** Chrome `#202c33`, canvas `#0b141a` (solid deep slate), AI bubble `#202c33` with `#e9edef` (12.13:1), user bubble `#005c4b` with `#e9edef` (6.77:1), secondary `#aebac1` (7.21:1), muted `#9ab0bc` (6.34:1), accent `#008069` with `#ffffff` (4.89:1) for solid buttons and `#25d366` with `#052917` (7.93:1) where bright highlight ink is used.

### Skin 2: Telegram
- **Light:** Chrome `#ffffff`, sidebar `#f4f6f9`, canvas soft sage `#d7ead3` to `#dcead9` (subtle hierarchy gradient separating canvas from white bubbles), AI bubble `#ffffff` with `#111827` (17.74:1), user bubble `#eeffde` with `#111827` (16.89:1), muted `#566474` (6.05:1), accent `#1c73cc` with `#ffffff` (4.80:1).
- **Dark:** Chrome `#17212b`, sidebar `#131c26`, canvas `#0e1621`, AI bubble `#182533` with `#f1f5f9` (14.19:1), user bubble `#2b5278` with `#f8fafc` (7.78:1), muted `#93a8be` (6.35:1), accent `#2574c4` with `#ffffff` (4.80:1).

### Skin 3: LINE
- **Light:** Chrome `#ffffff`, sidebar `#f7f9fc`, canvas `#8cabd9`, AI bubble `#ffffff` with `#111827` (17.74:1), user bubble `#95ec69` with `#0e2416` (11.29:1), outside metadata `#0b192c` on `#8cabd9` (7.52:1), accent `#048238` with `#ffffff` (4.93:1).
- **Dark:** Chrome `#1f2023`, sidebar `#1a1b1e`, canvas `#16171a`, AI bubble `#2a2c30` with `#f3f4f6` (12.71:1), user bubble `#4ce080` with `#042211` (9.89:1), outside metadata `#b0b8c2` on `#16171a` (8.95:1), accent `#22c55e` with `#052210` (7.42:1).

### Skin 4: BBM (BlackBerry Messenger)
- **Light:** Header bar `#006cb5` with `#ffffff` (5.51:1), sidebar `#f3f6fa`, canvas `#eef1f5`, AI bubble `#ffffff` with `#1c242c` and 3px left member-identity marker (functional speaker color, not decoration), user bubble `#daf0ff` with `#0f2537` (13.35:1), muted `#526270` (6.29:1), accent `#0069ad` with `#ffffff` (5.79:1).
- **Dark:** Header bar `#0c4d7a` with `#ffffff` (8.91:1), sidebar `#141b24`, canvas `#11161d`, AI bubble `#1b222c` with `#f1f5f9` and 3px left member-identity marker, user bubble `#173c59` with `#e8f4fd` (10.28:1), muted `#94a8bc` (6.55:1), accent `#196ea8` with `#ffffff` (5.47:1).

## 4. Typography, Radius, Elevation, and Glass Discipline

- **Typography (R-06):** Native system UI stack (`-apple-system, BlinkMacSystemFont, "Segoe UI", "PingFang SC", "Microsoft YaHei", sans-serif`) chosen deliberately for zero network font latency inside offline Tauri desktop/Android bundles and crisp CJK + Latin + Indonesian glyph metrics across Windows and Android. Monospace is restricted strictly to code blocks and inline code.
- **Radius Scale (R-11):** Cards and modals `12px`, inputs and standard buttons `8px to 10px`, avatars skin-driven (`50%` WhatsApp/Telegram/LINE, `8px` BBM, `10px` Default), pill `999px` restricted strictly to filter chips, unread counters, and skin-specific send controls where the messenger silhouette calls for it.
- **Elevation / Shadow (R-12):** Main lists, headers, and panels sit flat on hairline borders (`1px solid var(--border)`). Shadows are reserved strictly for elevated layers: modals, popovers, top toast notifications, and the floating scroll-to-bottom button.
- **Glassmorphism Dose Cap (R-10):** `backdrop-filter` is restricted to at most 2 floating contrast pill layers over user-uploaded custom chat wallpapers (date divider pill and outside speaker meta pill). Solid opaque surfaces everywhere else.

## 5. Responsive States and Accessibility Locks

- **Three Breakpoint Bands (R-03):**
  1. **Phone (`<= 599px` / Android):** Full-screen stage, 2-row spacious composer, horizontal member filter strip, persistent bottom tab bar with safe-area padding, minimum `44x44px` hit targets on header, nav, and primary composer actions, zero horizontal overflow.
  2. **Tablet / Compact Desktop (`600px to 1024px`):** Fluid pane widths with `min-width: 0`, 2-column compare grid collapse, icon labels adapt via container queries (`@container groupstage`).
  3. **Wide Desktop (`>= 1025px`):** Full 3-pane layout (icon rail + list column + conversation stage + optional detail drawer) with keyboard-accessible controls.
- **Accessibility Hard Gates (R-25, R-32, R-39):**
  - Viewport allows user zoom (`width=device-width, initial-scale=1.0, viewport-fit=cover`, no `user-scalable=no` or `maximum-scale=1.0`).
  - `<html lang>` stays synchronized with active app language (`zh-CN`, `en`, `id`).
  - Global base cursor affordance (`cursor: pointer` on enabled interactive elements, `cursor: not-allowed` on disabled controls).
  - High-contrast `:focus-visible` ring (`2px solid var(--focus-ring)`) on every interactive element; zero unreplaced `outline: none`.
  - Complete `@media (prefers-reduced-motion: reduce)` override.

## 6. One-Line Decision Reasons (R-31)

- **Why 5 selectable skins?** The product owner explicitly requested WhatsApp, Telegram, LINE, and BBM UI styles alongside Default so users can choose a familiar daily messenger feel.
- **Why solid warm sand in WhatsApp instead of dot grid?** Removes R-07 dot-pattern noise while preserving WhatsApp's unmistakable warm sand background and readability.
- **Why 3px left border on BBM assistant bubbles?** Functionally encodes each AI member's 8-color identity accent in multi-agent threads.
- **Why darken WhatsApp, Telegram, and LINE button accents?** Measured `contrast-check.py` proved the stock `#00a884` (3.03:1), `#3390ec` (3.31:1), and `#06c755` (2.26:1) failed WCAG AA with white text; calibrated shades keep the exact brand hue while passing `>= 4.80:1`.
- **Why system font stack?** Zero bundle bloat, instant first paint in Tauri WebView, and reliable rendering across Indonesian, English, and Simplified Chinese.
