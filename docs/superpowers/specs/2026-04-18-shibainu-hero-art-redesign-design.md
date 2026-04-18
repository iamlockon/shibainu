# Shibainu Hero Art Redesign Spec

**Date:** 2026-04-18
**Project:** `shibainu`
**Scope:** TUI layout and ASCII art redesign only

---

## Overview

This redesign makes the shiba the visual centerpiece of the application. The current TUI traps the dog in a narrow left sidebar, which makes the art feel decorative and limits fidelity. The new design promotes the shiba to a wide hero stage in the upper portion of the terminal and redraws the art as a more realistic three-quarter standing shiba with subtle motion.

This is a presentation upgrade, not a behavior rewrite. Chat, input, provider switching, and streaming remain intact unless layout changes require small supporting adjustments.

---

## Goals

- Make the shiba feel like the main character of the terminal, not a sidebar icon
- Redraw the dog so it reads as a real shiba inu silhouette
- Move the art into the upper portion of the terminal instead of the left pane
- Preserve chat readability and interaction flow below the art
- Keep animation restrained and believable

---

## Non-Goals

- No new slash commands
- No provider or streaming protocol changes
- No major widget behavior changes outside layout support
- No attempt at photo-realism beyond what ASCII can credibly support

---

## Layout Redesign

### Current Layout

- Title bar on top
- Narrow left art panel
- Chat and input stacked on the right
- Status bar on bottom

### New Layout

The body becomes a vertical stack:

1. **Title bar** — unchanged, 1 row
2. **Hero art stage** — wide upper section spanning most of the terminal width
3. **Conversation section** — chat history plus input below the hero stage
4. **Status bar** — unchanged, 1 row

### Hero Stage Placement

- The shiba should appear in the upper-left portion of the body, not centered as a logo
- The stage should span the full usable width of the body, with the art anchored toward the left
- Empty space to the right of the shiba is acceptable and desirable if it increases dramatic emphasis
- The art stage should reserve enough vertical height to protect the silhouette in ordinary terminal sizes

### Conversation Section

- Chat remains below the hero stage
- Input remains below chat
- The conversation region should still dominate vertical space once the hero section has a stable minimum height

---

## Art Direction

### Pose

The new shiba should use a **three-quarter standing pose** rather than a face-only portrait. The silhouette should suggest:

- upright triangular ears
- fox-like muzzle
- chest and shoulder mass
- front legs with readable stance
- compact hindquarters
- curled tail

### Visual Style

- Denser contour lines than the current icon-like frames
- Coherent body structure across all moods
- Less cartoon-symbol swapping, more silhouette-driven expression
- The dog should feel confident, alert, and slightly self-satisfied

### Positioning

- The dog sits toward the upper-left of the hero panel
- The stage should feel like a composition, not a centered sticker
- Horizontal room should be used to suggest body length and tail shape

---

## Animation Direction

Animation should stay subtle and realistic:

- small breathing shifts in the torso or shoulder line
- slight tail curl movement
- minor ear or head-angle changes

Mood should be expressed through small variations rather than completely different drawings:

- **Idle**: relaxed breathing, tiny tail motion
- **Thinking**: slight head tilt, focused ears
- **Responding**: alert head lift, slightly more active tail
- **Confused**: small head skew, uneven ear emphasis
- **Smug**: proud stance, lifted chin, tighter tail curl

The dog should still look like the same animal in every mood.

---

## Implementation Shape

### `src/tui/mod.rs`

- Replace the horizontal body split with a vertical body split
- Introduce a wide hero section in the upper body
- Render the shiba art in that top section
- Move chat and input to the lower section
- Keep title bar and status bar in place

### `src/tui/shiba_art.rs`

- Replace the small face-style frames with larger, wider frames
- Ensure every mood has a frame set on the new wider canvas
- Keep animation frame counts manageable and consistent where practical

### Supporting Widgets

- `status_bar.rs` and other widgets should only change if needed to fit the new composition cleanly
- Provider menu behavior should remain the same

---

## Constraints

- The TUI must still compile and render in standard terminal sizes
- The art cannot assume extremely wide terminals, but it should benefit from extra width
- The hero panel should degrade gracefully if the terminal becomes smaller
- The design should avoid introducing line wrapping that breaks the silhouette

---

## Testing and Verification

### Automated

- Keep or update existing frame-existence tests for all moods
- Keep or update frame-wrap tests for animation cycling
- Ensure the project still passes `cargo test`
- Ensure the project still passes `cargo build`

### Manual

- Confirm the shiba appears in the upper part of the terminal
- Confirm the dog reads as a three-quarter standing shiba
- Confirm the conversation flow remains readable below the hero stage
- Confirm the animation feels restrained rather than twitchy

---

## Success Criteria

This redesign succeeds if:

- the shiba is the first thing users notice
- the art looks like a deliberate shiba composition rather than a raw doodle
- the upper-terminal hero placement feels natural
- the chat UI remains practical and readable
- the dog’s mood changes read as the same character with subtle emotional variation
