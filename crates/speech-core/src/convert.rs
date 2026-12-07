//! Stream supported audio containers into a mono 16 kHz PCM WAV. Decoded audio
//! is not retained for the entire recording; output is installed atomically.
use std::{
    path::Path,
    time::{Duration, Instant},
};
use symphonia::core::{
    audio::SampleBuffer, codecs::DecoderOptions, formats::FormatOptions, io::MediaSourceStream,
    meta::MetadataOptions, probe::Hint,
};

const TARGET_RATE: u32 = 16_000;

pub fn to_wav_16k_mono(input: &str, output: &str) -> Result<(), String> {
    // Desktop imports may be longer than the headless request limit.
    convert_stream(input, output, Duration::from_secs(600), None)
}

pub fn to_wav_with_deadline(input: &str, output: &str, timeout: Duration) -> Result<(), String> {
    convert_stream(input, output, timeout, Some(3600))
}

fn convert_stream(
    input: &str,
    output: &str,
    timeout: Duration,
    max_seconds: Option<u64>,
) -> Result<(), String> {
    let started = Instant::now();
    let path = Path::new(input);
    let file = std::fs::File::open(path).map_err(|e| format!("Cannot open audio: {e}"))?;
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }
    let probed = symphonia::default::get_probe()
        .format(
            &hint,
            MediaSourceStream::new(Box::new(file), Default::default()),
            &FormatOptions::default(),
            &MetadataOptions::default(),
        )
        .map_err(|e| format!("Unsupported audio container: {e}"))?;
    let mut format = probed.format;
    let track = format
        .tracks()
        .iter()
        .find(|t| {
            t.codec_params.sample_rate.is_some()
                && t.codec_params.codec != symphonia::core::codecs::CODEC_TYPE_NULL
        })
        .ok_or("No audio track found")?;
    let params = track.codec_params.clone();
    let track_id = track.id;
    let rate = params.sample_rate.ok_or("Audio sample rate is missing")?;
    if !(1000..=384_000).contains(&rate) {
        return Err("Unsupported audio sample rate".into());
    }
    let mut decoder = symphonia::default::get_codecs()
        .make(&params, &DecoderOptions::default())
        .map_err(|e| format!("Unsupported audio codec: {e}"))?;
    let destination = Path::new(output);
    let parent = destination
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let temporary = tempfile::NamedTempFile::new_in(parent)
        .map_err(|e| e.to_string())?
        .into_temp_path();
    let mut writer = hound::WavWriter::create(
        &temporary,
        hound::WavSpec {
            channels: 1,
            sample_rate: TARGET_RATE,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        },
    )
    .map_err(|e| e.to_string())?;
    let mut samples_seen = 0u64;
    let mut outputs = 0u64;
    let mut previous = 0.0;
    let ratio = rate as f64 / TARGET_RATE as f64;
    let max_samples = max_seconds
        .and_then(|seconds| seconds.checked_mul(rate as u64))
        .unwrap_or(u64::MAX);
    let write = |writer: &mut hound::WavWriter<std::io::BufWriter<std::fs::File>>, value: f32| {
        writer
            .write_sample((value.clamp(-1.0, 1.0) * 32767.0) as i16)
            .map_err(|e| e.to_string())
    };
    loop {
        if started.elapsed() >= timeout {
            return Err("Audio conversion timed out".into());
        }
        let packet = match format.next_packet() {
            Ok(packet) => packet,
            Err(symphonia::core::errors::Error::IoError(ref e))
                if e.kind() == std::io::ErrorKind::UnexpectedEof =>
            {
                break
            }
            Err(e) => return Err(format!("Cannot read audio packets: {e}")),
        };
        if packet.track_id() != track_id {
            continue;
        }
        let decoded = decoder
            .decode(&packet)
            .map_err(|e| format!("Cannot decode audio: {e}"))?;
        let spec = *decoded.spec();
        let channels = spec.channels.count();
        if spec.rate != rate || channels == 0 || channels > 32 {
            return Err("Unsupported changing sample rate or channel count".into());
        }
        let mut buffer = SampleBuffer::<f32>::new(decoded.capacity() as u64, spec);
        buffer.copy_interleaved_ref(decoded);
        for frame in buffer.samples().chunks(channels) {
            let current = frame.iter().sum::<f32>() / channels as f32;
            while outputs as f64 * ratio <= samples_seen as f64 {
                let fraction =
                    (outputs as f64 * ratio - samples_seen as f64 + 1.0).clamp(0.0, 1.0) as f32;
                write(
                    &mut writer,
                    if samples_seen == 0 {
                        current
                    } else {
                        previous + (current - previous) * fraction
                    },
                )?;
                outputs += 1;
            }
            previous = current;
            samples_seen += 1;
            if samples_seen > max_samples {
                return Err(
                    "Audio exceeds the configured duration limit (headless: one hour)".into(),
                );
            }
        }
    }
    if samples_seen == 0 {
        return Err("No audio data decoded".into());
    }
    while outputs as f64 * ratio < samples_seen as f64 {
        write(&mut writer, previous)?;
        outputs += 1;
    }
    writer.finalize().map_err(|e| e.to_string())?;
    temporary.persist(destination).map_err(|e| e.to_string())?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_aac_in_mp4_with_video_before_audio() {
        let output =
            std::env::temp_dir().join(format!("oss-mp4-test-{}.wav", uuid::Uuid::new_v4()));
        let input = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/aac-video.mp4");
        to_wav_16k_mono(input, output.to_str().unwrap()).unwrap();
        let mut wav = hound::WavReader::open(&output).unwrap();
        assert_eq!(wav.spec().sample_rate, 16_000);
        assert_eq!(wav.spec().channels, 1);
        assert_eq!(wav.spec().bits_per_sample, 16);
        // AAC priming/padding can add a frame around this one-second fixture.
        assert!(
            (15_500..17_000).contains(&wav.duration()),
            "duration: {}",
            wav.duration()
        );
        assert!(wav.samples::<i16>().any(|s| s.unwrap().abs() > 100));
        drop(wav);
        std::fs::remove_file(output).unwrap();
    }

    #[test]
    fn rejects_video_without_an_audio_track() {
        let output =
            std::env::temp_dir().join(format!("oss-no-audio-{}.wav", uuid::Uuid::new_v4()));
        let input = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/video-only.mp4");
        assert!(to_wav_16k_mono(input, output.to_str().unwrap()).is_err());
        assert!(!output.exists());
    }
    #[test]
    fn streaming_resampling_preserves_duration_and_failed_conversion_preserves_destination() {
        let temp = tempfile::tempdir().unwrap();
        for rate in [8_000, 16_000, 44_100, 48_000] {
            let input = temp.path().join("source.wav");
            let output = temp.path().join("converted.wav");
            let mut writer = hound::WavWriter::create(
                &input,
                hound::WavSpec {
                    channels: 2,
                    sample_rate: rate,
                    bits_per_sample: 16,
                    sample_format: hound::SampleFormat::Int,
                },
            )
            .unwrap();
            for i in 0..rate {
                let sample = ((i as f32 * 440.0 * std::f32::consts::TAU / rate as f32).sin()
                    * 12_000.0) as i16;
                writer.write_sample(sample).unwrap();
                writer.write_sample(sample).unwrap();
            }
            writer.finalize().unwrap();
            to_wav_16k_mono(input.to_str().unwrap(), output.to_str().unwrap()).unwrap();
            let mut reader = hound::WavReader::open(&output).unwrap();
            assert_eq!(reader.duration(), 16_000, "input rate {rate}");
            assert!(reader.samples::<i16>().any(|s| s.unwrap().abs() > 5_000));
            drop(reader);
            let previous = std::fs::read(&output).unwrap();
            assert!(to_wav_with_deadline(
                input.to_str().unwrap(),
                output.to_str().unwrap(),
                Duration::ZERO
            )
            .is_err());
            assert_eq!(std::fs::read(output).unwrap(), previous);
        }
    }
    #[test]
    fn duration_cap_is_explicit_and_does_not_limit_desktop_imports() {
        let temp = tempfile::tempdir().unwrap();
        let input = temp.path().join("source.wav");
        let output = temp.path().join("output.wav");
        let mut writer = hound::WavWriter::create(
            &input,
            hound::WavSpec {
                channels: 1,
                sample_rate: 1000,
                bits_per_sample: 16,
                sample_format: hound::SampleFormat::Int,
            },
        )
        .unwrap();
        for _ in 0..2000 {
            writer.write_sample(5000i16).unwrap();
        }
        writer.finalize().unwrap();
        assert!(convert_stream(
            input.to_str().unwrap(),
            output.to_str().unwrap(),
            Duration::from_secs(5),
            Some(1)
        )
        .is_err());
        assert!(!output.exists());
        convert_stream(
            input.to_str().unwrap(),
            output.to_str().unwrap(),
            Duration::from_secs(5),
            None,
        )
        .unwrap();
        assert_eq!(hound::WavReader::open(output).unwrap().duration(), 32000);
    }
}
