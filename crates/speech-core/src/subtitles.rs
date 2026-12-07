//! Media offsets come from Whisper, never processing/wall-clock durations.
use crate::dictionary::Dictionary;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TimedSegment {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
}

pub fn wav_duration_ms(path: &std::path::Path) -> Result<u64, String> {
    let reader = hound::WavReader::open(path).map_err(|e| e.to_string())?;
    Ok(u64::from(reader.duration()) * 1000 / u64::from(reader.spec().sample_rate))
}

pub fn parse_whisper(
    bytes: &[u8],
    duration_ms: u64,
    dictionary: &Dictionary,
) -> Result<Vec<TimedSegment>, String> {
    let data: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|e| format!("Invalid Whisper timing JSON: {e}"))?;
    let entries = data["transcription"]
        .as_array()
        .ok_or("Whisper did not return media segments")?;
    let mut segments = Vec::new();
    let mut previous_end = 0;
    for entry in entries {
        let text = entry["text"]
            .as_str()
            .ok_or("Segment text is missing")?
            .trim();
        if text.is_empty() {
            continue;
        }
        let start_ms = entry["offsets"]["from"]
            .as_u64()
            .ok_or("Invalid segment start offset")?;
        let end_ms = entry["offsets"]["to"]
            .as_u64()
            .ok_or("Invalid segment end offset")?;
        // Whisper uses 10 ms ticks. Permit at most two ticks of rounding at
        // the media end and clamp that small excess to the actual WAV length.
        if start_ms < previous_end || end_ms <= start_ms || end_ms > duration_ms.saturating_add(20)
        {
            return Err("Whisper returned nonchronological or out-of-media segment times".into());
        }
        let end_ms = end_ms.min(duration_ms);
        if end_ms <= start_ms {
            return Err("Segment starts after the end of the media".into());
        }
        segments.push(TimedSegment {
            start_ms,
            end_ms,
            text: dictionary.apply_corrections(text),
        });
        previous_end = end_ms;
    }
    Ok(segments)
}

pub fn plain_stdout(text: &str) -> String {
    let regex =
        regex::Regex::new(r"(?m)^\s*\[\d{2}:\d{2}:\d{2}\.\d{3} --> \d{2}:\d{2}:\d{2}\.\d{3}\]\s?")
            .unwrap();
    regex.replace_all(text, "").trim().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn parse(start: i64, end: i64, duration: u64) -> Result<Vec<TimedSegment>, String> {
        parse_whisper(&serde_json::to_vec(&json!({"transcription":[{"offsets":{"from":start,"to":end},"text":" Hé OpenAC! "}]})).unwrap(), duration, &Dictionary::default())
    }
    #[test]
    fn validates_media_offsets_and_preserves_unicode_and_spelling_rules() {
        assert_eq!(
            parse(0, 1000, 1000).unwrap()[0],
            TimedSegment {
                start_ms: 0,
                end_ms: 1000,
                text: "Hé OpenAEC!".into()
            }
        );
        assert_eq!(parse(0, 1020, 1000).unwrap()[0].end_ms, 1000);
        for (start, end) in [(-1, 500), (500, 500), (1001, 1020), (0, 1021)] {
            assert!(parse(start, end, 1000).is_err());
        }
        let unordered = json!({"transcription":[{"offsets":{"from":500,"to":800},"text":"first"},{"offsets":{"from":700,"to":900},"text":"overlap"}]});
        assert!(parse_whisper(
            &serde_json::to_vec(&unordered).unwrap(),
            1000,
            &Dictionary::default()
        )
        .is_err());
        assert_eq!(
            plain_stdout(
                "[00:00:00.000 --> 00:00:01.000]  Hé\n[00:00:02.000 --> 00:00:03.000]  wereld"
            ),
            " Hé\n wereld".trim()
        );
    }
}
