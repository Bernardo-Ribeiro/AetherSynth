use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::PathBuf;

use eframe::egui::{ColorImage, Context, TextureHandle, TextureOptions};

const SHM_MAGIC: u32 = 0x4145_5448; // "AETH"
const HEADER_SIZE: usize = 16;

/// Reads double-buffered 640x360 RGB camera frames from POSIX shared memory
/// and uploads them directly into a reusable GPU texture (zero CPU upscale).
pub struct CameraTextureFeed {
    path: PathBuf,
    file: Option<File>,
    last_seq: u32,
    raw_buf: Vec<u8>,
    pub texture: Option<TextureHandle>,
    pub width: usize,
    pub height: usize,
}

impl CameraTextureFeed {
    pub fn new() -> Self {
        let path = if let Ok(env_path) = std::env::var("CAM_SHM_PATH") {
            PathBuf::from(env_path)
        } else {
            #[cfg(target_os = "linux")]
            {
                if std::path::Path::new("/dev/shm").is_dir() {
                    PathBuf::from("/dev/shm/aethersynth_cam.shm")
                } else {
                    std::env::temp_dir().join("aethersynth_cam.shm")
                }
            }
            #[cfg(not(target_os = "linux"))]
            {
                std::env::temp_dir().join("aethersynth_cam.shm")
            }
        };
        Self {
            path,
            file: None,
            last_seq: 0,
            raw_buf: vec![0u8; 640 * 360 * 3],
            texture: None,
            width: 640,
            height: 360,
        }
    }

    pub fn poll_and_upload(&mut self, ctx: &Context) -> bool {
        if self.file.is_none() {
            if let Ok(f) = File::open(&self.path) {
                self.file = Some(f);
            } else {
                return false;
            }
        }

        let file = match self.file.as_mut() {
            Some(f) => f,
            None => return false,
        };

        let mut header = [0u8; HEADER_SIZE];
        if file.seek(SeekFrom::Start(0)).is_err() || file.read_exact(&mut header).is_err() {
            self.file = None;
            return false;
        }

        let magic = u32::from_le_bytes([header[0], header[1], header[2], header[3]]);
        let w = u32::from_le_bytes([header[4], header[5], header[6], header[7]]) as usize;
        let h = u32::from_le_bytes([header[8], header[9], header[10], header[11]]) as usize;
        let seq = u32::from_le_bytes([header[12], header[13], header[14], header[15]]);

        if magic != SHM_MAGIC || w == 0 || h == 0 || w > 1920 || h > 1080 || seq == 0 {
            return false;
        }
        if seq == self.last_seq {
            return false;
        }

        let frame_bytes = w * h * 3;
        if self.raw_buf.len() != frame_bytes {
            self.raw_buf.resize(frame_bytes, 0);
        }

        let slot = (seq & 1) as usize;
        let offset = (HEADER_SIZE + slot * frame_bytes) as u64;
        if file.seek(SeekFrom::Start(offset)).is_err()
            || file.read_exact(&mut self.raw_buf).is_err()
        {
            return false;
        }

        self.width = w;
        self.height = h;
        self.last_seq = seq;

        let image = ColorImage::from_rgb([w, h], &self.raw_buf);
        match self.texture.as_mut() {
            Some(tex) => {
                tex.set(image, TextureOptions::LINEAR);
            }
            None => {
                self.texture = Some(ctx.load_texture("aether_camera", image, TextureOptions::LINEAR));
            }
        }
        true
    }
}
