use std::{
    io::{self, Write},
    sync::mpsc,
    thread::JoinHandle,
};

use crate::renderer::{
    RenderError,
    profile::{self, Stage},
};

// Two recycled frames bound the queue without allocating on every readback.
const FRAME_BUFFERS: usize = 2;

pub(super) struct Encoder {
    frames: Option<mpsc::Sender<Vec<u8>>>,
    recycled: Option<mpsc::Receiver<Vec<u8>>>,
    writer: Option<JoinHandle<io::Result<()>>>,
    allocated_frames: usize,
    muxing: bool,
    finalizing: Option<std::time::Instant>,
    directory: std::path::PathBuf,
    output: std::path::PathBuf,
    audio: Option<std::io::BufWriter<std::fs::File>>,
    silent: bool,
    owns_output: bool,
    child: Option<std::process::Child>,
}

impl Encoder {
    pub fn new(
        output_path: &std::path::Path,
        resolution: (u32, u32),
        fps: u32,
        silent: bool,
    ) -> Result<Self, RenderError> {
        static NEXT_EXPORT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

        let directory = loop {
            let id = NEXT_EXPORT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let path =
                std::env::temp_dir().join(format!("kinematic-audio-{}-{id}", std::process::id()));

            match std::fs::create_dir(&path) {
                Ok(()) => break path,
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error.into()),
            }
        };
        let mut encoder = Self {
            frames: None,
            recycled: None,
            writer: None,
            allocated_frames: 0,
            muxing: false,
            finalizing: None,
            child: None,
            directory,
            output: output_path.to_owned(),
            audio: None,
            silent,
            owns_output: false,
        };

        encoder.audio = Some(std::io::BufWriter::new(std::fs::File::create(
            encoder.directory.join("audio.f32"),
        )?));

        let resolution = format!("{}x{}", resolution.0, resolution.1);
        let fps = fps.to_string();
        let mut child = std::process::Command::new(crate::dependencies::executable("ffmpeg")?)
            .args([
                "-n",
                "-f",
                "rawvideo",
                "-pixel_format",
                "rgba",
                "-video_size",
                &resolution,
                "-framerate",
                &fps,
                "-i",
                "-",
                "-vf",
                "vflip,format=yuv420p",
                "-c:v",
                "libx264",
                "-preset",
                "slow",
                "-crf",
                "18",
                "-tune",
                "animation",
            ])
            .arg(encoder.directory.join("video.mp4"))
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .stderr(if silent {
                std::process::Stdio::null()
            } else {
                std::process::Stdio::inherit()
            })
            .spawn()?;
        let stdin = child.stdin.take().ok_or_else(|| {
            RenderError::Io(std::io::Error::other(
                "FFmpeg standard input could not be opened.",
            ))
        })?;

        encoder.child = Some(child);

        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(output_path)?;

        encoder.owns_output = true;

        let (frames, input) = mpsc::channel::<Vec<u8>>();
        let (recycle, recycled) = mpsc::channel();
        encoder.writer = Some(
            std::thread::Builder::new()
                .name("Video encoder".into())
                .spawn(move || {
                    let mut stdin = stdin;
                    for frame in input {
                        let started = profile::begin();
                        let result = stdin.write_all(&frame);
                        profile::end(Stage::Pipe, started);
                        result?;
                        if recycle.send(frame).is_err() {
                            break;
                        }
                    }

                    Ok(())
                })?,
        );
        encoder.frames = Some(frames);
        encoder.recycled = Some(recycled);

        Ok(encoder)
    }

    pub fn try_frame_buffer(&mut self, size: usize) -> Result<Option<Vec<u8>>, RenderError> {
        match self.recycled.as_ref().unwrap().try_recv() {
            Ok(frame) => Ok(Some(frame)),
            Err(mpsc::TryRecvError::Empty) if self.allocated_frames < FRAME_BUFFERS => {
                self.allocated_frames += 1;

                Ok(Some(vec![0; size]))
            }
            Err(mpsc::TryRecvError::Empty) => Ok(None),
            Err(mpsc::TryRecvError::Disconnected) => Err(pipe_closed().into()),
        }
    }

    pub fn write_frame(&self, frame: Vec<u8>) -> Result<(), RenderError> {
        self.frames
            .as_ref()
            .unwrap()
            .send(frame)
            .map_err(|_| pipe_closed())?;

        Ok(())
    }

    pub fn write_audio(&mut self, samples: &[f32]) -> Result<(), RenderError> {
        let audio = self
            .audio
            .as_mut()
            .expect("Audio file must remain open during export.");
        let mut bytes = [0; 4096];

        for samples in samples.chunks(bytes.len() / 4) {
            for (destination, sample) in bytes.chunks_exact_mut(4).zip(samples) {
                destination.copy_from_slice(&sample.to_le_bytes());
            }
            audio.write_all(&bytes[..samples.len() * 4])?;
        }

        Ok(())
    }

    pub fn poll_finish(&mut self) -> Result<bool, RenderError> {
        if self.frames.take().is_some() {
            self.finalizing = profile::begin();
        }

        if let Some(writer) = &self.writer {
            if !writer.is_finished() {
                return Ok(false);
            }

            self.writer
                .take()
                .unwrap()
                .join()
                .map_err(|_| io::Error::other("Video encoder thread panicked."))??;

            if let Some(mut audio) = self.audio.take() {
                audio.flush()?;
            }
        }

        let Some(status) = self.child.as_mut().unwrap().try_wait()? else {
            return Ok(false);
        };
        self.child.take();

        if !status.success() {
            return Err(RenderError::FfmpegFailed(status));
        }

        if self.muxing {
            self.owns_output = false;
            profile::end(Stage::Finalize, self.finalizing.take());

            return Ok(true);
        }

        self.child = Some(
            std::process::Command::new(crate::dependencies::executable("ffmpeg")?)
                .arg("-y")
                .arg("-i")
                .arg(self.directory.join("video.mp4"))
                .args(["-f", "f32le", "-ar", "48000", "-ac", "2", "-i"])
                .arg(self.directory.join("audio.f32"))
                .args([
                    "-map",
                    "0:v:0",
                    "-map",
                    "1:a:0",
                    "-c:v",
                    "copy",
                    "-c:a",
                    "aac",
                    "-b:a",
                    "192k",
                    "-movflags",
                    "+faststart",
                ])
                .arg(&self.output)
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(if self.silent {
                    std::process::Stdio::null()
                } else {
                    std::process::Stdio::inherit()
                })
                .spawn()?,
        );
        self.muxing = true;

        Ok(false)
    }
}

fn pipe_closed() -> io::Error {
    io::Error::new(io::ErrorKind::BrokenPipe, "The FFmpeg frame pipe closed.")
}

impl Drop for Encoder {
    fn drop(&mut self) {
        self.frames.take();
        self.recycled.take();

        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }

        if let Some(writer) = self.writer.take() {
            let _ = writer.join();
        }

        self.audio.take();

        if self.owns_output {
            let _ = std::fs::remove_file(&self.output);
        }

        let _ = std::fs::remove_dir_all(&self.directory);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::audio::{AudioEvents, SAMPLE_RATE, Sound, SoundEvent, limit};

    #[test]
    #[ignore = "Requires FFmpeg with libx264 and AAC."]
    fn canceling_with_a_queued_frame_removes_the_incomplete_export() {
        let output = std::env::temp_dir().join(format!(
            "kinematic-canceled-encoder-{}.mp4",
            std::process::id(),
        ));
        let mut encoder = Encoder::new(&output, (1920, 1080), 30, true).unwrap();
        let directory = encoder.directory.clone();
        let frame = encoder.try_frame_buffer(1920 * 1080 * 4).unwrap().unwrap();

        encoder.write_frame(frame).unwrap();
        drop(encoder);

        assert!(!output.exists());
        assert!(!directory.exists());
    }

    #[test]
    #[ignore = "Requires FFmpeg with libx264 and AAC."]
    fn exported_audio_keeps_sample_timing_and_cleans_temporary_files() {
        let output =
            std::env::temp_dir().join(format!("kinematic-audio-test-{}.mp4", std::process::id()));
        let mut encoder = Encoder::new(&output, (2, 2), 30, true).unwrap();
        let directory = encoder.directory.clone();
        let sound = Sound::preset("boink").unwrap();
        let mut audio = AudioEvents::default();

        audio.scheduled.push(SoundEvent {
            time: 0.25,
            offset: 0,
            frames: sound.sample_count(),
            samples: sound.samples(),
            gain: 0.2,
            pan: 0.0,
        });
        audio.clips.push(SoundEvent {
            time: 0.5,
            offset: 240,
            frames: 480,
            samples: sound.samples(),
            gain: 0.4,
            pan: -0.5,
        });

        let mut samples = vec![[0.0; 2]; SAMPLE_RATE as usize];

        audio.mix(0.0, 0, &mut samples);

        let expected = limit(samples);

        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        for (frame, chunk) in expected.chunks(3200).enumerate() {
            encoder.write_audio(chunk).unwrap();
            let mut buffer = loop {
                if let Some(buffer) = encoder.try_frame_buffer(16).unwrap() {
                    break buffer;
                }

                assert!(std::time::Instant::now() < deadline);
                std::thread::sleep(std::time::Duration::from_millis(1));
            };
            buffer.fill(frame as u8);
            encoder.write_frame(buffer).unwrap();
        }

        while !encoder.poll_finish().unwrap() {
            assert!(std::time::Instant::now() < deadline);
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        drop(encoder);

        assert!(!directory.exists());

        let decoded =
            std::process::Command::new(crate::dependencies::executable("ffmpeg").unwrap())
                .args(["-v", "error", "-i"])
                .arg(&output)
                .args(["-map", "0:a:0", "-f", "f32le", "-acodec", "pcm_f32le", "-"])
                .output()
                .unwrap();

        std::fs::remove_file(output).unwrap();

        assert!(decoded.status.success());

        let actual = decoded
            .stdout
            .chunks_exact(4)
            .map(|bytes| f32::from_le_bytes(bytes.try_into().unwrap()))
            .collect::<Vec<_>>();

        assert!(actual.len() >= expected.len());
        assert!(actual[..19_200].iter().all(|value| value.abs() < 0.001));
        assert!(
            actual[24_000..30_000]
                .iter()
                .any(|value| value.abs() > 0.01)
        );

        let error = actual
            .iter()
            .zip(&expected)
            .map(|(a, b)| (a - b).powi(2))
            .sum::<f32>()
            / expected.len() as f32;

        assert!(error.sqrt() < 0.01, "AAC error: {}.", error.sqrt());

        let encoder = Encoder::new(
            &std::env::temp_dir().join("unused-kinematic-audio.mp4"),
            (2, 2),
            30,
            true,
        )
        .unwrap();
        let directory = encoder.directory.clone();

        drop(encoder);

        assert!(!directory.exists());
    }
}
