use std::{
    cell::RefCell,
    collections::VecDeque,
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

use glow::HasContext;

#[derive(Clone, Copy)]
pub(crate) enum Stage {
    Evaluation,
    Render,
    Audio,
    Readback,
    ReadbackGpu,
    Pipe,
    Finalize,
    ShaderSource,
    ShaderEffect,
}

const LABELS: [&str; 9] = [
    "Scene evaluation (CPU)",
    "Render submission (CPU, includes shader submission)",
    "Audio preparation (CPU, includes evaluation for audio)",
    "Readback submission, polling and copy (CPU)",
    "Frame readback (GPU)",
    "FFmpeg pipe writes (worker wall time)",
    "FFmpeg finalization (wall time)",
    "Shader input (GPU)",
    "Shader effect (GPU)",
];

static ACTIVE: AtomicBool = AtomicBool::new(false);
static TOTALS: Mutex<[(Duration, u64); LABELS.len()]> =
    Mutex::new([(Duration::ZERO, 0); LABELS.len()]);

struct GpuSample {
    stage: Stage,
    start: glow::NativeQuery,
    end: glow::NativeQuery,
}

thread_local! {
    static QUERIES: RefCell<VecDeque<GpuSample>> = RefCell::default();
}

pub(crate) fn start() {
    if std::env::var_os("KINEMATIC_EXPORT_PROFILE").is_some_and(|value| value == "1") {
        *TOTALS.lock().unwrap() = [(Duration::ZERO, 0); LABELS.len()];
        ACTIVE.store(true, Ordering::Relaxed);
    }
}

pub(crate) fn begin() -> Option<Instant> {
    ACTIVE.load(Ordering::Relaxed).then(Instant::now)
}

pub(crate) fn end(stage: Stage, started: Option<Instant>) {
    if let Some(started) = started {
        record(stage, started.elapsed());
    }
}

pub(crate) fn elapsed(stage: Stage, started: Instant) {
    if ACTIVE.load(Ordering::Relaxed) {
        record(stage, started.elapsed());
    }
}

fn record(stage: Stage, duration: Duration) {
    let mut totals = TOTALS.lock().unwrap();
    let total = &mut totals[stage as usize];
    total.0 += duration;
    total.1 += 1;
}

pub(crate) fn gpu<T>(gl: &glow::Context, stage: Stage, run: impl FnOnce() -> T) -> T {
    if !ACTIVE.load(Ordering::Relaxed) {
        return run();
    }

    collect_queries(gl, false);
    let sample = QUERIES.with_borrow(|queries| {
        if queries.len() >= 256 {
            return None;
        }

        unsafe {
            let start = gl.create_query().ok()?;
            let Ok(end) = gl.create_query() else {
                gl.delete_query(start);

                return None;
            };

            Some(GpuSample { stage, start, end })
        }
    });

    if let Some(sample) = sample {
        unsafe { gl.query_counter(sample.start, glow::TIMESTAMP) };
        let result = run();
        unsafe { gl.query_counter(sample.end, glow::TIMESTAMP) };
        QUERIES.with_borrow_mut(|queries| queries.push_back(sample));

        result
    } else {
        run()
    }
}

fn collect_queries(gl: &glow::Context, finish: bool) {
    QUERIES.with_borrow_mut(|queries| {
        while let Some(sample) = queries.front() {
            unsafe {
                if !finish
                    && gl.get_query_parameter_u32(sample.end, glow::QUERY_RESULT_AVAILABLE) == 0
                {
                    break;
                }

                let start = gl.get_query_parameter_u64(sample.start, glow::QUERY_RESULT);
                let end = gl.get_query_parameter_u64(sample.end, glow::QUERY_RESULT);
                if let Some(elapsed) = end.checked_sub(start) {
                    record(sample.stage, Duration::from_nanos(elapsed));
                }

                gl.delete_query(sample.start);
                gl.delete_query(sample.end);
            }
            queries.pop_front();
        }
    });
}

pub(crate) fn finish(gl: &glow::Context) {
    if !ACTIVE.swap(false, Ordering::Relaxed) {
        return;
    }

    collect_queries(gl, true);
    eprintln!("Export timings. Stages can overlap.");

    for (label, (duration, samples)) in LABELS.iter().zip(TOTALS.lock().unwrap().iter()) {
        eprintln!(
            "{label}: {:.2} ms ({samples} samples).",
            duration.as_secs_f64() * 1000.0
        );
    }
}
