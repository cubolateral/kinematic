pub(crate) mod canvases;
pub(crate) mod editor_guides;
mod encoder;
mod image_shaders;
pub(crate) mod plan;
pub(crate) mod profile;
pub(crate) mod shader_programs;
pub(crate) mod target;

use glow::HasContext;

use crate::renderer::encoder::Encoder;

const READBACK_BUFFER_COUNT: usize = 2;

pub enum FrameResult {
    Submitted(Option<f32>),
    Pending,
    Finished,
}

struct Export {
    encoder: Encoder,
    output_path: std::path::PathBuf,
    frame_count: u64,
    frame_index: u64,
    readback_index: u64,
    fps: u32,
}

struct Readback {
    buffer: glow::NativeBuffer,
    fence: Option<glow::NativeFence>,
}

impl Readback {
    fn clear_fence(&mut self, gl: &glow::Context) {
        if let Some(fence) = self.fence.take() {
            unsafe { gl.delete_sync(fence) };
        }
    }

    fn ready(&self, gl: &glow::Context) -> Result<bool, RenderError> {
        let fence = self.fence.expect("Queued readback must have a fence.");

        match unsafe { gl.client_wait_sync(fence, glow::SYNC_FLUSH_COMMANDS_BIT, 0) } {
            glow::ALREADY_SIGNALED | glow::CONDITION_SATISFIED => Ok(true),
            glow::TIMEOUT_EXPIRED => Ok(false),
            _ => Err(RenderError::Graphics(
                "OpenGL frame readback wait failed.".into(),
            )),
        }
    }
}

pub struct Renderer {
    output_directory: std::path::PathBuf,
    export: Option<Export>,
    readback_buffers: Option<(usize, [Readback; READBACK_BUFFER_COUNT])>,
    message: Option<String>,
    frame_size: usize,
    progress: f32,
    succeeded: bool,
}

impl Renderer {
    pub fn new(resolution: (u32, u32)) -> Self {
        Self {
            output_directory: "output".into(),
            export: None,
            readback_buffers: None,
            message: None,
            frame_size: frame_size(resolution).unwrap_or(0),
            progress: 0.0,
            succeeded: false,
        }
    }

    pub(crate) fn set_project_root(&mut self, root: &std::path::Path) {
        self.output_directory = root.join("output");
    }

    pub fn start(
        &mut self,
        project_name: &str,
        resolution: (u32, u32),
        fps: u32,
        duration: f32,
        silent: bool,
    ) -> bool {
        match self.start_export(project_name, resolution, fps, duration, silent) {
            Ok(export) => {
                self.export = Some(export);
                self.message = None;
                self.progress = 0.0;
                self.succeeded = false;

                true
            }

            Err(error) => {
                self.message = Some(error.to_string());

                false
            }
        }
    }

    pub fn cancel(&mut self) {
        self.message = Some(match self.discard_export() {
            Ok(()) => "Export canceled.".to_owned(),
            Err(error) => {
                format!("Export canceled, but its incomplete file could not be removed: {error}.")
            }
        });
    }

    pub fn screenshot(
        &mut self,
        gl: &glow::Context,
        framebuffer: glow::NativeFramebuffer,
        project_name: &str,
        resolution: (u32, u32),
    ) {
        match save_screenshot(
            gl,
            framebuffer,
            project_name,
            resolution,
            &self.output_directory,
        ) {
            Ok(path) => {
                self.message = Some(format!("Screenshot saved: {}.", path.display()));
            }

            Err(error) => self.message = Some(error.to_string()),
        }
    }

    pub(crate) fn audio_range(&self) -> Option<(u64, u64)> {
        self.export
            .as_ref()
            .filter(|export| export.frame_index < export.frame_count)
            .map(|export| {
                let rate = u64::from(crate::core::audio::SAMPLE_RATE);
                let fps = u64::from(export.fps);
                let sample = |frame| (frame * rate + fps / 2) / fps;

                (sample(export.frame_index), sample(export.frame_index + 1))
            })
    }

    pub(crate) fn write_audio(&mut self, samples: &[f32]) -> Result<(), RenderError> {
        self.export
            .as_mut()
            .expect("Export must be active.")
            .encoder
            .write_audio(samples)
    }

    pub fn process_frame(
        &mut self,
        gl: &glow::Context,
        framebuffer: glow::NativeFramebuffer,
        resolution: (u32, u32),
    ) -> Result<FrameResult, RenderError> {
        self.ensure_readback_buffers(gl)?;

        let export = self
            .export
            .as_mut()
            .expect("An export must be active while processing a frame.");
        let (_, buffers) = self
            .readback_buffers
            .as_mut()
            .expect("Readback buffers must exist while processing a frame.");

        if export.frame_index == 0 {
            for readback in buffers.iter_mut() {
                readback.clear_fence(gl);
            }
        } else if export.readback_index < export.frame_index {
            let readback = &mut buffers[export.readback_index as usize % READBACK_BUFFER_COUNT];
            if readback.ready(gl)?
                && let Some(mut frame) = export.encoder.try_frame_buffer(self.frame_size)?
            {
                read_frame(gl, readback.buffer, &mut frame)?;
                export.encoder.write_frame(frame)?;
                readback.clear_fence(gl);
                export.readback_index += 1;
            }
        }

        if export.frame_index < export.frame_count {
            if export.frame_index - export.readback_index == READBACK_BUFFER_COUNT as u64 {
                return Ok(FrameResult::Pending);
            }

            let readback = &mut buffers[export.frame_index as usize % READBACK_BUFFER_COUNT];
            readback.fence = Some(enqueue_readback(
                gl,
                framebuffer,
                resolution,
                readback.buffer,
            )?);

            export.frame_index += 1;
            self.progress = export.frame_index as f32 / export.frame_count as f32;

            return Ok(FrameResult::Submitted(
                (export.frame_index < export.frame_count)
                    .then(|| frame_time(export.frame_index, export.fps)),
            ));
        }

        if export.readback_index < export.frame_count || !export.encoder.poll_finish()? {
            return Ok(FrameResult::Pending);
        }

        let output_path = self.export.take().unwrap().output_path;
        self.message = Some(format!("Export completed: {}.", output_path.display()));
        self.succeeded = true;

        Ok(FrameResult::Finished)
    }

    pub fn fail(&mut self, error: &RenderError) {
        let _ = self.discard_export();

        self.message = Some(error.to_string());
    }

    pub(crate) fn succeeded(&self) -> bool {
        self.succeeded
    }

    pub fn progress(&self) -> f32 {
        self.progress
    }

    pub fn message(&self) -> Option<&str> {
        self.message.as_deref()
    }

    pub fn shutdown(&mut self, gl: &glow::Context) {
        let _ = self.discard_export();
        self.release_readback_buffers(gl);
    }

    fn release_readback_buffers(&mut self, gl: &glow::Context) {
        if let Some((_, buffers)) = self.readback_buffers.take() {
            unsafe {
                gl.bind_buffer(glow::PIXEL_PACK_BUFFER, None);

                for mut readback in buffers {
                    readback.clear_fence(gl);
                    gl.delete_buffer(readback.buffer);
                }
            }
        }
    }

    fn start_export(
        &mut self,
        project_name: &str,
        resolution: (u32, u32),
        fps: u32,
        duration: f32,
        silent: bool,
    ) -> Result<Export, RenderError> {
        validate_project(project_name, resolution, fps, duration)?;

        let frame_size = frame_size(resolution)?;

        std::fs::create_dir_all(&self.output_directory)?;

        let output_path = available_path(&self.output_directory, project_name, "mp4");
        let encoder = Encoder::new(&output_path, resolution, fps, silent)?;
        let frame_count = frame_count(duration, fps);

        self.frame_size = frame_size;

        Ok(Export {
            encoder,
            output_path,
            frame_count,
            frame_index: 0,
            readback_index: 0,
            fps,
        })
    }

    fn ensure_readback_buffers(&mut self, gl: &glow::Context) -> Result<(), RenderError> {
        if self
            .readback_buffers
            .as_ref()
            .is_some_and(|(size, _)| *size == self.frame_size)
        {
            return Ok(());
        }
        self.release_readback_buffers(gl);

        let buffer_size = i32::try_from(self.frame_size).map_err(|_| {
            RenderError::InvalidProject("Project frame size is too large for OpenGL.".to_owned())
        })?;
        let first = create_readback_buffer(gl, buffer_size)?;
        let second = match create_readback_buffer(gl, buffer_size) {
            Ok(buffer) => buffer,
            Err(error) => {
                unsafe {
                    gl.bind_buffer(glow::PIXEL_PACK_BUFFER, None);
                    gl.delete_buffer(first.buffer);
                }

                return Err(error);
            }
        };

        unsafe {
            gl.bind_buffer(glow::PIXEL_PACK_BUFFER, None);
            gl.pixel_store_i32(glow::PACK_ALIGNMENT, 1);
        }

        self.readback_buffers = Some((self.frame_size, [first, second]));

        Ok(())
    }

    fn discard_export(&mut self) -> std::io::Result<()> {
        let Some(export) = self.export.take() else {
            return Ok(());
        };
        let output_path = export.output_path.clone();

        drop(export);

        remove_output_file(&output_path)
    }
}

#[derive(Debug)]
pub enum RenderError {
    InvalidProject(String),
    Graphics(String),
    Io(std::io::Error),
    FfmpegFailed(std::process::ExitStatus),
}

impl std::fmt::Display for RenderError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidProject(message) | Self::Graphics(message) => formatter.write_str(message),
            Self::Io(error) => write!(formatter, "Output I/O failed: {error}."),
            Self::FfmpegFailed(status) => {
                write!(
                    formatter,
                    "FFmpeg exited unsuccessfully with status {status}."
                )
            }
        }
    }
}

impl std::error::Error for RenderError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}

impl From<std::io::Error> for RenderError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

fn validate_project(
    name: &str,
    resolution: (u32, u32),
    fps: u32,
    duration: f32,
) -> Result<(), RenderError> {
    let path = std::path::Path::new(name);
    let mut components = path.components();
    let valid_name = matches!(components.next(), Some(std::path::Component::Normal(_)))
        && components.next().is_none();

    if !valid_name {
        return Err(RenderError::InvalidProject(
            "Project name must be a non-empty file name.".to_owned(),
        ));
    }

    if resolution.0 == 0 || resolution.1 == 0 {
        return Err(RenderError::InvalidProject(
            "Project resolution must be greater than zero.".to_owned(),
        ));
    }

    if !resolution.0.is_multiple_of(2) || !resolution.1.is_multiple_of(2) {
        return Err(RenderError::InvalidProject(
            "Project resolution must use even dimensions for YUV 4:2:0 output.".to_owned(),
        ));
    }

    if fps == 0 {
        return Err(RenderError::InvalidProject(
            "Project frame rate must be greater than zero.".to_owned(),
        ));
    }

    if !duration.is_finite() || duration < 0.0 {
        return Err(RenderError::InvalidProject(
            "Project duration must be a finite, non-negative value.".to_owned(),
        ));
    }

    frame_size(resolution)?;

    Ok(())
}

fn available_path(directory: &std::path::Path, name: &str, extension: &str) -> std::path::PathBuf {
    let initial = directory.join(format!("{name}.{extension}"));

    if !initial.exists() {
        return initial;
    }

    for index in 0_u64.. {
        let candidate = directory.join(format!("{name}-{index}.{extension}"));

        if !candidate.exists() {
            return candidate;
        }
    }

    unreachable!("A free output file name must exist.")
}

fn remove_output_file(path: &std::path::Path) -> std::io::Result<()> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

fn save_screenshot(
    gl: &glow::Context,
    framebuffer: glow::NativeFramebuffer,
    project_name: &str,
    resolution: (u32, u32),
    output_directory: &std::path::Path,
) -> Result<std::path::PathBuf, RenderError> {
    validate_project(project_name, resolution, 1, 0.0)?;

    let size = frame_size(resolution)?;
    let row_bytes = usize::try_from(resolution.0).unwrap() * 4;
    let mut pixels = vec![0; size];

    unsafe {
        gl.bind_buffer(glow::PIXEL_PACK_BUFFER, None);
        gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(framebuffer));
        gl.read_buffer(glow::COLOR_ATTACHMENT0);
        gl.pixel_store_i32(glow::PACK_ALIGNMENT, 1);
        gl.read_pixels(
            0,
            0,
            resolution.0 as i32,
            resolution.1 as i32,
            glow::RGBA,
            glow::UNSIGNED_BYTE,
            glow::PixelPackData::Slice(Some(&mut pixels)),
        );
        gl.bind_framebuffer(glow::READ_FRAMEBUFFER, None);
    }

    let height = usize::try_from(resolution.1).unwrap();

    for row in 0..height / 2 {
        let opposite = height - row - 1;
        let (top, bottom) = pixels.split_at_mut(opposite * row_bytes);

        top[row * row_bytes..(row + 1) * row_bytes].swap_with_slice(&mut bottom[..row_bytes]);
    }

    let info = skia_safe::ImageInfo::new(
        (resolution.0 as i32, resolution.1 as i32),
        skia_safe::ColorType::RGBA8888,
        skia_safe::AlphaType::Opaque,
        None,
    );
    let image =
        skia_safe::images::raster_from_data(&info, skia_safe::Data::new_copy(&pixels), row_bytes)
            .ok_or_else(|| RenderError::Graphics("Screenshot image creation failed.".to_owned()))?;
    let png = image
        .encode(None, skia_safe::EncodedImageFormat::PNG, None)
        .ok_or_else(|| RenderError::Graphics("Screenshot PNG encoding failed.".to_owned()))?;

    std::fs::create_dir_all(output_directory)?;

    let path = available_path(
        output_directory,
        &format!("{project_name}-screenshot"),
        "png",
    );
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)?;

    std::io::Write::write_all(&mut file, png.as_bytes())?;

    Ok(path)
}

fn frame_count(duration: f32, fps: u32) -> u64 {
    ((duration * fps as f32).ceil() as u64).max(1)
}

fn frame_time(frame_index: u64, fps: u32) -> f32 {
    frame_index as f32 / fps as f32
}

fn frame_size(resolution: (u32, u32)) -> Result<usize, RenderError> {
    let size = usize::try_from(resolution.0)
        .ok()
        .and_then(|width| {
            usize::try_from(resolution.1)
                .ok()
                .and_then(|height| width.checked_mul(height))
        })
        .and_then(|pixels| pixels.checked_mul(4))
        .ok_or_else(|| {
            RenderError::InvalidProject("Project frame size is too large.".to_owned())
        })?;

    i32::try_from(size).map_err(|_| {
        RenderError::InvalidProject("Project frame size is too large for OpenGL.".to_owned())
    })?;

    Ok(size)
}

fn enqueue_readback(
    gl: &glow::Context,
    framebuffer: glow::NativeFramebuffer,
    resolution: (u32, u32),
    buffer: glow::NativeBuffer,
) -> Result<glow::NativeFence, RenderError> {
    unsafe {
        gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(framebuffer));
        gl.read_buffer(glow::COLOR_ATTACHMENT0);
        gl.bind_buffer(glow::PIXEL_PACK_BUFFER, Some(buffer));
        profile::gpu(gl, profile::Stage::ReadbackGpu, || {
            gl.read_pixels(
                0,
                0,
                resolution.0 as i32,
                resolution.1 as i32,
                glow::RGBA,
                glow::UNSIGNED_BYTE,
                glow::PixelPackData::BufferOffset(0),
            );
        });
        gl.bind_buffer(glow::PIXEL_PACK_BUFFER, None);
        gl.bind_framebuffer(glow::READ_FRAMEBUFFER, None);
        gl.fence_sync(glow::SYNC_GPU_COMMANDS_COMPLETE, 0)
            .map_err(|error| {
                RenderError::Graphics(format!("OpenGL readback fence creation failed: {error}."))
            })
    }
}

fn read_frame(
    gl: &glow::Context,
    buffer: glow::NativeBuffer,
    frame: &mut [u8],
) -> Result<(), RenderError> {
    unsafe {
        gl.bind_buffer(glow::PIXEL_PACK_BUFFER, Some(buffer));

        let pointer = gl.map_buffer_range(
            glow::PIXEL_PACK_BUFFER,
            0,
            frame.len() as i32,
            glow::MAP_READ_BIT,
        );

        if pointer.is_null() {
            gl.bind_buffer(glow::PIXEL_PACK_BUFFER, None);

            return Err(RenderError::Graphics(
                "OpenGL frame readback mapping failed.".to_owned(),
            ));
        }

        frame.copy_from_slice(std::slice::from_raw_parts(pointer, frame.len()));

        gl.unmap_buffer(glow::PIXEL_PACK_BUFFER);
        gl.bind_buffer(glow::PIXEL_PACK_BUFFER, None);
    }

    Ok(())
}

fn create_readback_buffer(gl: &glow::Context, buffer_size: i32) -> Result<Readback, RenderError> {
    let buffer = unsafe { gl.create_buffer() }.map_err(|error| {
        RenderError::Graphics(format!("OpenGL readback buffer creation failed: {error}."))
    })?;

    unsafe {
        gl.bind_buffer(glow::PIXEL_PACK_BUFFER, Some(buffer));
        gl.buffer_data_size(glow::PIXEL_PACK_BUFFER, buffer_size, glow::STREAM_READ);
    }

    Ok(Readback {
        buffer,
        fence: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn available_path_adds_an_incrementing_suffix_for_existing_files() {
        let directory = std::env::temp_dir().join(format!(
            "kinematic-output-path-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));

        std::fs::create_dir_all(&directory).unwrap();

        let initial = directory.join("Example project.mp4");

        assert_eq!(
            available_path(&directory, "Example project", "mp4"),
            initial,
        );

        std::fs::write(&initial, []).unwrap();

        let first_suffix = directory.join("Example project-0.mp4");

        assert_eq!(
            available_path(&directory, "Example project", "mp4"),
            first_suffix,
        );

        std::fs::write(&first_suffix, []).unwrap();

        assert_eq!(
            available_path(&directory, "Example project", "mp4"),
            directory.join("Example project-1.mp4"),
        );

        std::fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn incomplete_output_removal_accepts_existing_and_missing_files() {
        let path = std::env::temp_dir().join(format!(
            "kinematic-incomplete-export-{}-{:?}.mp4",
            std::process::id(),
            std::thread::current().id()
        ));

        std::fs::write(&path, b"incomplete").unwrap();

        remove_output_file(&path).unwrap();

        assert!(!path.exists());

        remove_output_file(&path).unwrap();
    }

    #[test]
    fn project_validation_rejects_directory_components() {
        assert!(validate_project("../Example", (1280, 720), 60, 1.0).is_err());
        assert!(validate_project("", (1280, 720), 60, 1.0).is_err());
    }

    #[test]
    fn project_validation_accepts_export_values() {
        assert!(validate_project("Example", (1280, 720), 60, 1.0).is_ok());
    }

    #[test]
    fn frame_count_covers_the_project_duration() {
        assert_eq!(frame_count(1.0, 60), 60);
        assert_eq!(frame_count(1.01, 60), 61);
        assert_eq!(frame_count(0.0, 60), 1);
    }

    #[test]
    fn frame_time_advances_by_the_project_frame_duration() {
        assert!((frame_time(1, 60) - 1.0 / 60.0).abs() < f32::EPSILON);
        assert!((frame_time(30, 60) - 0.5).abs() < f32::EPSILON);
    }
}
