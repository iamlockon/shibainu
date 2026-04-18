use crate::providers::Mood;

const IDLE_FRAMES: &[&str] = &[
    r#"
  / \__
 (    @\_
 /         O
/   (_____/
/_____/  U
    "#,
    r#"
  / \__
 (    @\_
 /         O
/   (_____/
/_____/ U-
    "#,
    r#"
  / \__
 (    @\_
 /         O
/   (_____/
/_____/  U
    "#,
    r#"
  / \__
 (    @\_
 /         O
/   (_____/
/-____/  U
    "#,
];

const THINKING_FRAMES: &[&str] = &[
    r#"
  / \__
 ( o  @\_
 /    ?    O
/   (_____/
/_____/  U
    "#,
    r#"
  / \__
 ( -  @\_
 /    ?    O
/   (_____/
/_____/  U
    "#,
    r#"
  / \__
 ( o  @\_
 /    ??   O
/   (_____/
/_____/  U
    "#,
    r#"
  / \__
 ( ~  @\_
 /    ?    O
/   (_____/
/_____/  U
    "#,
];

const RESPONDING_FRAMES: &[&str] = &[
    r#"
  / \__
 ( ^  @\_
 /    !    O
/   (_____/
\_____/  U
    "#,
    r#"
  / \__
 ( ^  @\_
 /    !!   O
/   (_____/
/_____/  U
    "#,
    r#"
  / \__
 ( ^  @\_
 /    !    O
/   (_____/
\______/ U
    "#,
    r#"
  / \__
 ( ^  @\_
 /    !    O
/  (_____/
/_____/  U
    "#,
];

const CONFUSED_FRAMES: &[&str] = &[
    r#"
  /  \__
 (  ?  @\_
 /          O
/   (_____/
/_____/   U
    "#,
    r#"
  / \__
 ( ?   @\_
 /          O
/   (_____/
/_____/   U
    "#,
    r#"
  / \__
 (  ?  @\_
 /          O
/   (_____/
/_____/   U
    "#,
    r#"
   / \__
 ( ?   @\_
 /          O
/   (_____/
/_____/   U
    "#,
];

const SMUG_FRAMES: &[&str] = &[
    r#"
  / \__
 ( ~  @\_
 /    *    O
/   (_____/
/_____/  U
    "#,
    r#"
  / \__
 ( ~  @\_
 /   * *   O
/   (_____/
/_____/  U
    "#,
    r#"
  / \__
 ( ~  @\_
 /    *    O
/  (_______/
/_____/  U
    "#,
];

pub struct ShibaArt;

impl ShibaArt {
    pub fn frames_for(mood: &Mood) -> &'static [&'static str] {
        match mood {
            Mood::Idle => IDLE_FRAMES,
            Mood::Thinking => THINKING_FRAMES,
            Mood::Responding => RESPONDING_FRAMES,
            Mood::Confused => CONFUSED_FRAMES,
            Mood::Smug => SMUG_FRAMES,
        }
    }

    pub fn frame_at(mood: &Mood, tick: u64) -> &'static str {
        let frames = Self::frames_for(mood);
        frames[(tick as usize) % frames.len()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_moods_have_frames() {
        let moods = [Mood::Idle, Mood::Thinking, Mood::Responding, Mood::Confused, Mood::Smug];
        for mood in &moods {
            assert!(!ShibaArt::frames_for(mood).is_empty(), "no frames for {:?}", mood);
        }
    }

    #[test]
    fn frame_at_wraps_around() {
        let frames = ShibaArt::frames_for(&Mood::Idle);
        let n = frames.len() as u64;
        assert_eq!(ShibaArt::frame_at(&Mood::Idle, 0), ShibaArt::frame_at(&Mood::Idle, n));
    }
}
