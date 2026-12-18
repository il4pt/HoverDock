use parking_lot::Mutex;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

pub fn read_json(path: &Path) -> Option<Value> {
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()
}

pub fn write_json(path: &Path, v: &Value) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(v).unwrap_or_default())?;
    std::fs::rename(&tmp, path)
}

pub struct Store {
    path: PathBuf,
    data: Mutex<Value>,
    pending: Mutex<bool>,
}

impl Store {
    pub fn open(path: PathBuf, defaults: Value) -> Arc<Store> {
        let data = read_json(&path).unwrap_or(defaults);
        Arc::new(Store { path, data: Mutex::new(data), pending: Mutex::new(false) })
    }

    pub fn get(&self) -> Value {
        self.data.lock().clone()
    }

    pub fn with<R>(&self, f: impl FnOnce(&mut Value) -> R) -> R {
        let r = f(&mut self.data.lock());
        r
    }

    pub fn set(self: &Arc<Self>, v: Value) {
        *self.data.lock() = v;
        self.save_soon();
    }

    pub fn save_soon(self: &Arc<Self>) {
        let mut p = self.pending.lock();
        if *p {
            return;
        }
        *p = true;
        let me = self.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(250));
            me.flush();
        });
    }

    pub fn flush(&self) {
        *self.pending.lock() = false;
        let v = self.data.lock().clone();
        let _ = write_json(&self.path, &v);
    }

    /// Like `flush`, for files with secrets. Only this account may read the result.
    pub fn flush_private(&self) {
        self.flush();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&self.path, std::fs::Permissions::from_mode(0o600));
        }
    }
}

pub fn arg(args: &[Value], i: usize) -> Value {
    args.get(i).cloned().unwrap_or(Value::Null)
}

pub fn arg_s(args: &[Value], i: usize) -> String {
    match args.get(i) {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

pub fn now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}

pub fn new_id() -> String {
    use rand::Rng;
    let mut r = rand::rng();
    format!("{:x}{:06x}", now_ms(), r.random_range(0..0xffffff))
}

pub fn merge(base: &mut Value, patch: &Value) {
    if let (Some(b), Some(p)) = (base.as_object_mut(), patch.as_object()) {
        for (k, v) in p {
            b.insert(k.clone(), v.clone());
        }
    }
}
