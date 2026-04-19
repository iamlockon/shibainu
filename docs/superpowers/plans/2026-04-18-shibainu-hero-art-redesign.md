# Shibainu Hero Art Redesign Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Redesign the TUI so the shiba appears as a wide upper-terminal hero composition with more realistic ASCII art and restrained animation.

**Architecture:** Keep the existing title bar, status bar, chat, input, and provider menu behavior, but replace the body’s left/right split with a top/bottom composition. Promote the shiba into a dedicated hero stage in the upper body and redraw all mood frames on a wider canvas so the dog reads as a three-quarter standing shiba instead of a sidebar icon.

**Tech Stack:** Rust 2024, `ratatui`, `crossterm`, existing `tui` module structure, unit tests with `cargo test`

---

## File Structure

```
src/
  tui/
    mod.rs                 — hero-stage layout and draw composition
    shiba_art.rs           — widened three-quarter shiba frames and frame metadata tests
    chat.rs                — unchanged unless lower conversation layout requires minor fit adjustments
    input.rs               — unchanged unless lower conversation layout requires minor fit adjustments
    status_bar.rs          — unchanged unless the new composition requires tighter wording
```

### Responsibilities

- `src/tui/mod.rs`
  - owns the screen layout
  - should expose small layout helpers if needed so the hero/body split can be tested without full TUI rendering
- `src/tui/shiba_art.rs`
  - owns all ASCII frames
  - should add small helper tests for wider-canvas guarantees and frame consistency
- `src/tui/chat.rs`, `src/tui/input.rs`, `src/tui/status_bar.rs`
  - only touched if the new top-heavy layout exposes spacing issues

---

## Task 1: Refactor TUI Layout For A Top Hero Stage

**Files:**
- Modify: `src/tui/mod.rs`

- [ ] **Step 1: Write the failing layout test(s)**

Add focused tests in `src/tui/mod.rs` for a small layout helper, for example:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::layout::Rect;

    #[test]
    fn layout_reserves_upper_hero_stage() {
        let layout = compute_layout(Rect::new(0, 0, 100, 30));
        assert!(layout.hero.height >= 10);
        assert!(layout.hero.width > layout.conversation.width / 2);
        assert!(layout.hero.y < layout.conversation.y);
    }
}
```

- [ ] **Step 2: Run the targeted test to verify it fails**

Run: `cargo test layout_reserves_upper_hero_stage`

Expected: FAIL because `compute_layout` (or equivalent testable helper) does not exist yet

- [ ] **Step 3: Add a small testable layout helper and update `draw()`**

Implement a helper that computes:

- `title`
- `hero`
- `conversation`
- `chat`
- `input`
- `status`

Then update `draw()` to:

- keep the title bar at 1 row
- reserve a fixed or minimum-height hero stage in the upper body
- render the shiba art into the hero stage
- render chat and input below the hero stage
- keep the status bar at the bottom

Suggested shape:

```rust
struct ComputedLayout {
    title: Rect,
    hero: Rect,
    conversation: Rect,
    chat: Rect,
    input: Rect,
    status: Rect,
}

fn compute_layout(area: Rect) -> ComputedLayout {
    // title + body + status
    // body => hero + conversation
    // conversation => chat + input
}
```

- [ ] **Step 4: Run the targeted test to verify it passes**

Run: `cargo test layout_reserves_upper_hero_stage`

Expected: PASS

- [ ] **Step 5: Verify the full TUI module still compiles**

Run: `cargo test tui`

Expected: PASS

- [ ] **Step 6: Commit**

```bash
git add src/tui/mod.rs
git commit -m "feat: move shiba art into top hero stage"
```

---

## Task 2: Replace The Sidebar Icon With Wider Hero-Scale Shiba Frames

**Files:**
- Modify: `src/tui/shiba_art.rs`

- [ ] **Step 1: Write the failing wider-canvas test(s)**

Add tests that verify the widened art contract, for example:

```rust
#[test]
fn idle_frame_uses_wider_canvas() {
    let frame = ShibaArt::frame_at(&Mood::Idle, 0);
    let max_width = frame.lines().map(|line| line.len()).max().unwrap_or(0);
    assert!(max_width >= 28);
}

#[test]
fn all_mood_frames_share_consistent_scale() {
    let moods = [Mood::Idle, Mood::Thinking, Mood::Responding, Mood::Confused, Mood::Smug];
    for mood in moods {
        for frame in ShibaArt::frames_for(&mood) {
            let max_width = frame.lines().map(|line| line.len()).max().unwrap_or(0);
            assert!(max_width >= 28, "frame too narrow for {:?}", mood);
        }
    }
}
```

- [ ] **Step 2: Run the targeted test to verify it fails**

Run: `cargo test idle_frame_uses_wider_canvas`

Expected: FAIL because the current frames are still too small/narrow

- [ ] **Step 3: Redraw the shiba as a three-quarter standing hero**

Replace the current icon-style frames with a wider composition that:

- reads as a shiba body, not only a face
- includes ears, muzzle, chest, legs, hindquarters, and curled tail
- anchors naturally toward the left side of the hero stage
- uses subtle variations per mood instead of entirely different drawings

Target characteristics:

- wider canvas than the current 22-column art
- similar body silhouette across all moods
- subtle breathing and tail/ear/head motion only

- [ ] **Step 4: Keep and update the existing frame tests**

Ensure these still pass:

- `all_moods_have_frames`
- `frame_at_wraps_around`

If frame sizes or formatting change, update only what is necessary to keep the tests meaningful.

- [ ] **Step 5: Run the art-focused tests to verify they pass**

Run: `cargo test shiba_art`

Expected: PASS

- [ ] **Step 6: Commit**

```bash
git add src/tui/shiba_art.rs
git commit -m "feat: add hero-scale shiba art frames"
```

---

## Task 3: Fit The Lower Conversation Area To The New Composition

**Files:**
- Modify: `src/tui/chat.rs` (only if needed)
- Modify: `src/tui/input.rs` (only if needed)
- Modify: `src/tui/status_bar.rs` (only if needed)
- Modify: `src/tui/mod.rs`

- [ ] **Step 1: Write a small regression test if helper extraction makes it practical**

If `compute_layout` or another helper already exists from Task 1, add a focused test such as:

```rust
#[test]
fn layout_keeps_chat_below_hero_stage() {
    let layout = compute_layout(Rect::new(0, 0, 100, 30));
    assert!(layout.chat.y >= layout.conversation.y);
    assert!(layout.chat.height > layout.input.height);
}
```

If no additional helper test is practical, skip adding a new unit test and rely on build + manual verification.

- [ ] **Step 2: Run the targeted test (if added) to verify it fails**

Run: `cargo test layout_keeps_chat_below_hero_stage`

Expected: FAIL if the new test was added before the layout adjustment

- [ ] **Step 3: Make only the minimal supporting UI adjustments**

Tune the lower section so that:

- chat remains readable below the hero stage
- the input box still has stable height
- the status bar wording still fits the narrower remaining width if needed

Do not redesign provider menu or other unrelated widgets.

- [ ] **Step 4: Run focused tests and a full build**

Run: `cargo test`

Expected: PASS

Run: `cargo build`

Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add src/tui/mod.rs src/tui/chat.rs src/tui/input.rs src/tui/status_bar.rs
git commit -m "feat: tune conversation layout under hero shiba stage"
```

---

## Task 4: Manual TUI Verification

**Files:**
- No code changes required unless issues are found

- [ ] **Step 1: Launch the TUI for manual inspection**

Run:

```bash
XDG_CONFIG_HOME=/tmp/shibainu-hero-check ANTHROPIC_API_KEY=dummy cargo run
```

Expected:

- the shiba appears in the upper part of the terminal
- the dog reads as a three-quarter standing shiba
- the composition feels upper-left anchored rather than centered like a logo
- chat remains below the art and readable

- [ ] **Step 2: Check interaction still feels correct**

In the running TUI:

- type `q` and confirm it stays in the input
- type `/provider` and confirm the popup still appears
- exit with `Ctrl+C` or `/exit`

Expected: interaction behavior remains intact

- [ ] **Step 3: If manual issues are found, fix them and rerun verification**

Run: `cargo test && cargo build`

Expected: PASS after any fixes

- [ ] **Step 4: Commit final polish if needed**

```bash
git add src/tui/mod.rs src/tui/shiba_art.rs src/tui/chat.rs src/tui/input.rs src/tui/status_bar.rs
git commit -m "feat: polish hero shiba layout and rendering"
```

