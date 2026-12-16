use crate::models::Gender;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use zune_jpeg::JpegDecoder;

pub type RgbaImage = (u32, u32, Arc<[u8]>);

pub trait AssetLoader {
    fn load_bytes(&self, rel_path: &str) -> Option<Vec<u8>>;
    /// The same files for another thread.
    fn share(&self) -> crate::voice::Load;
}

pub struct FsAssetLoader {
    pub root: PathBuf,
}

impl AssetLoader for FsAssetLoader {
    fn load_bytes(&self, rel_path: &str) -> Option<Vec<u8>> {
        std::fs::read(self.root.join(rel_path)).ok()
    }
    fn share(&self) -> crate::voice::Load {
        let l = FsAssetLoader { root: self.root.clone() };
        Arc::new(move |p| l.load_bytes(p))
    }
}

#[cfg(target_os = "android")]
pub struct AndroidAssetLoader {
    pub app: winit::platform::android::activity::AndroidApp,
}

#[cfg(target_os = "android")]
impl AssetLoader for AndroidAssetLoader {
    fn load_bytes(&self, rel_path: &str) -> Option<Vec<u8>> {
        use std::ffi::CString;
        let cpath = CString::new(rel_path).ok()?;
        let mut asset = self.app.asset_manager().open(&cpath)?;
        asset.buffer().ok().map(|b| b.to_vec())
    }
    fn share(&self) -> crate::voice::Load {
        let l = AndroidAssetLoader { app: self.app.clone() };
        Arc::new(move |p| l.load_bytes(p))
    }
}

pub struct ImageCache {
    loader: Box<dyn AssetLoader>,
    pub figures: crate::figures::Figures,
    atlas_cache: HashMap<String, Option<RgbaImage>>,
}

impl ImageCache {
    pub fn new(loader: Box<dyn AssetLoader>, exercises: &[crate::models::Exercise]) -> Self {
        Self {
            figures: crate::figures::Figures::new(loader.as_ref(), exercises),
            loader,
            atlas_cache: HashMap::with_capacity(48),
        }
    }

    pub fn share(&self) -> crate::voice::Load {
        self.loader.share()
    }

    /// Any file that ships with the app.
    pub fn bytes(&self, path: &str) -> Option<Vec<u8>> {
        self.loader.load_bytes(path)
    }

    pub fn get_muscle_atlas(&mut self, gender: Gender, key: &str) -> Option<RgbaImage> {
        let rel = format!("muscle_atlas/{}_{}.jpg", gender.prefix(), key);
        if let Some(entry) = self.atlas_cache.get(&rel) {
            return entry.clone();
        }
        let decoded = self
            .loader
            .load_bytes(&rel)
            .and_then(|bytes| decode_jpeg_rgba(&bytes));
        self.atlas_cache.insert(rel, decoded.clone());
        decoded
    }

    pub fn get_hunter_banner(&mut self, gender: Gender) -> Option<RgbaImage> {
        let rel = format!("muscle_atlas/hunter_{}.jpg", gender.prefix());
        if let Some(entry) = self.atlas_cache.get(&rel) {
            return entry.clone();
        }
        let decoded = self
            .loader
            .load_bytes(&rel)
            .and_then(|bytes| decode_jpeg_rgba(&bytes));
        self.atlas_cache.insert(rel, decoded.clone());
        decoded
    }

}

fn decode_jpeg_rgba(bytes: &[u8]) -> Option<RgbaImage> {
    let mut decoder = JpegDecoder::new(bytes);
    let rgb = decoder.decode().ok()?;
    let info = decoder.info()?;
    let w = info.width as u32;
    let h = info.height as u32;
    let px_count = (w * h) as usize;
    let mut rgba = vec![255u8; px_count * 4];
    if rgb.len() >= px_count * 3 {
        for i in 0..px_count {
            rgba[i * 4] = rgb[i * 3];
            rgba[i * 4 + 1] = rgb[i * 3 + 1];
            rgba[i * 4 + 2] = rgb[i * 3 + 2];
            rgba[i * 4 + 3] = 255;
        }
    } else if rgb.len() >= px_count {
        for i in 0..px_count {
            let g = rgb[i];
            rgba[i * 4] = g;
            rgba[i * 4 + 1] = g;
            rgba[i * 4 + 2] = g;
            rgba[i * 4 + 3] = 255;
        }
    } else {
        return None;
    }
    Some((w, h, Arc::from(rgba.into_boxed_slice())))
}
