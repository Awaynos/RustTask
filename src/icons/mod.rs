use crate::win;
use egui::{ColorImage, Context, TextureHandle, TextureId, TextureOptions};
use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};

struct Job {
    key: String,
    path: String,
    ctx: Context,
}

#[derive(Default)]
struct Inner {
    ready: HashMap<String, Option<TextureHandle>>,
    pending: HashSet<String>,
}

enum Action {
    Return(Option<TextureId>),
    Enqueue,
}

impl Inner {
    fn action(&mut self, key: &str, has_path: bool) -> Action {
        if let Some(entry) = self.ready.get(key) {
            return Action::Return(entry.as_ref().map(|h| h.id()));
        }
        if !has_path {
            self.ready.insert(key.to_string(), None);
            return Action::Return(None);
        }
        if self.pending.insert(key.to_string()) {
            Action::Enqueue
        } else {
            Action::Return(None)
        }
    }

    fn complete(&mut self, key: &str, handle: Option<TextureHandle>) {
        self.pending.remove(key);
        self.ready.insert(key.to_string(), handle);
    }
}

pub struct IconCache {
    inner: Arc<Mutex<Inner>>,
    tx: Option<Sender<Job>>,
}

impl Default for IconCache {
    fn default() -> Self {
        Self::new()
    }
}

impl IconCache {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(Mutex::new(Inner::default())),
            tx: None,
        }
    }

    pub fn get(&mut self, ctx: &Context, key: &str, path: Option<&str>) -> Option<TextureId> {
        let path = path.filter(|p| !p.trim().is_empty());
        let action = match self.inner.lock() {
            Ok(mut inner) => inner.action(key, path.is_some()),
            Err(_) => return None,
        };
        match action {
            Action::Return(id) => return id,
            Action::Enqueue => {}
        }
        let Some(path) = path else {
            return None;
        };
        let Some(tx) = self.sender() else {
            if let Ok(mut inner) = self.inner.lock() {
                inner.complete(key, None);
            }
            return None;
        };
        let job = Job {
            key: key.to_string(),
            path: path.to_string(),
            ctx: ctx.clone(),
        };
        if tx.send(job).is_err() {
            if let Ok(mut inner) = self.inner.lock() {
                inner.complete(key, None);
            }
        }
        None
    }

    fn sender(&mut self) -> Option<Sender<Job>> {
        if let Some(tx) = &self.tx {
            return Some(tx.clone());
        }
        let (tx, rx) = mpsc::channel::<Job>();
        let inner = Arc::clone(&self.inner);
        let spawned = std::thread::Builder::new()
            .name("icon-loader".into())
            .spawn(move || worker(rx, inner))
            .is_ok();
        if spawned {
            self.tx = Some(tx.clone());
            Some(tx)
        } else {
            None
        }
    }
}

fn worker(rx: Receiver<Job>, inner: Arc<Mutex<Inner>>) {
    while let Ok(job) = rx.recv() {
        if Arc::strong_count(&inner) <= 1 {
            break;
        }
        let handle = load_texture(&job.ctx, &job.key, &job.path);
        if let Ok(mut guard) = inner.lock() {
            guard.complete(&job.key, handle);
        }
        job.ctx.request_repaint();
    }
}

fn load_texture(ctx: &Context, key: &str, path: &str) -> Option<TextureHandle> {
    let (w, h, rgba) = win::extract_icon(path)?;
    if w == 0 || h == 0 || rgba.len() < (w as usize) * (h as usize) * 4 {
        return None;
    }
    let image = ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
    Some(ctx.load_texture(format!("icon:{}", key), image, TextureOptions::LINEAR))
}
