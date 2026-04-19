use crate::providers::TokenStream;
use anyhow::Result;
use futures::{Stream, StreamExt};
use rand::Rng;
use tokio::time::{sleep, Duration};

const INTERJECTIONS: &[&str] = &[
    "...woof...",
    " such ponder... ",
    " wow ",
    " very think ",
    " much consider ",
];
const INITIAL_THINKING_DELAY_MS: u64 = 1_600;
const SLOW_TYPE_DELAY_MS: u64 = 70;
const PAUSE_RANGE_MS: std::ops::RangeInclusive<u64> = 180..=420;
const PAUSE_THRESHOLD_RANGE: std::ops::RangeInclusive<usize> = 3..=8;

pub struct StreamProcessor {
    inner: TokenStream,
    token_count: usize,
    next_pause_at: usize,
    slow_type: bool,
    first_token_delivered: bool,
}

impl StreamProcessor {
    pub fn new(inner: TokenStream) -> Self {
        let mut rng = rand::thread_rng();
        let next_pause_at = rng.gen_range(PAUSE_THRESHOLD_RANGE);
        let slow_type = rng.gen_bool(0.1);
        Self {
            inner,
            token_count: 0,
            next_pause_at,
            slow_type,
            first_token_delivered: false,
        }
    }

    pub fn next_pause_threshold(rng: &mut impl Rng) -> usize {
        rng.gen_range(PAUSE_THRESHOLD_RANGE)
    }

    pub fn should_interject(rng: &mut impl Rng) -> bool {
        rng.gen_bool(0.08)
    }

    pub fn random_interjection(rng: &mut impl Rng) -> &'static str {
        let idx = rng.gen_range(0..INTERJECTIONS.len());
        INTERJECTIONS[idx]
    }
}

pub async fn process_stream(inner: TokenStream) -> impl Stream<Item = Result<String>> {
    use async_stream::stream;
    let slow_type = rand::thread_rng().gen_bool(0.1);
    let mut next_pause_at: usize = rand::thread_rng().gen_range(PAUSE_THRESHOLD_RANGE);
    let mut token_count = 0usize;

    // Hold the thinking mood long enough to actually register in the UI.
    sleep(Duration::from_millis(INITIAL_THINKING_DELAY_MS)).await;

    stream! {
        let mut inner = inner;
        while let Some(result) = inner.next().await {
            let token = match result {
                Ok(t) => t,
                Err(e) => { yield Err(e); return; }
            };

            token_count += 1;

            if slow_type {
                sleep(Duration::from_millis(SLOW_TYPE_DELAY_MS)).await;
            }

            if token_count >= next_pause_at {
                let pause_ms = rand::thread_rng().gen_range(PAUSE_RANGE_MS);
                sleep(Duration::from_millis(pause_ms)).await;
                next_pause_at = token_count + rand::thread_rng().gen_range(PAUSE_THRESHOLD_RANGE);

                if rand::thread_rng().gen_bool(0.08) {
                    let idx = rand::thread_rng().gen_range(0..INTERJECTIONS.len());
                    yield Ok(INTERJECTIONS[idx].to_string());
                }
            }

            yield Ok(token);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures::stream;

    #[test]
    fn next_pause_threshold_in_range() {
        let mut rng = rand::thread_rng();
        for _ in 0..100 {
            let t = StreamProcessor::next_pause_threshold(&mut rng);
            assert!(PAUSE_THRESHOLD_RANGE.contains(&t));
        }
    }

    #[test]
    fn interjection_is_valid() {
        let mut rng = rand::thread_rng();
        let s = StreamProcessor::random_interjection(&mut rng);
        assert!(INTERJECTIONS.contains(&s));
    }

    #[tokio::test]
    async fn passes_all_tokens_through() {
        let tokens = vec![
            Ok("hello".to_string()),
            Ok(" world".to_string()),
            Ok("!".to_string()),
        ];
        let inner: TokenStream = Box::pin(stream::iter(tokens));
        let processed: Vec<_> = process_stream(inner).await.collect().await;
        let text: String = processed
            .into_iter()
            .filter_map(|r| r.ok())
            .filter(|s| !INTERJECTIONS.contains(&s.as_str()))
            .collect();
        assert_eq!(text, "hello world!");
    }
}
