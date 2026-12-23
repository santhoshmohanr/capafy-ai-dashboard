use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

use serde::{Serialize, de::DeserializeOwned};
use tokio::{fs, sync::RwLock};

use crate::app_state::WidgetState;

#[derive(Clone)]
pub struct MemoryStore {
    state: Arc<RwLock<WidgetState>>,
    state_path: PathBuf,
}

impl MemoryStore {
    pub async fn new(data_dir: impl AsRef<Path>) -> anyhow::Result<Self> {
        tracing::info!("Initializing the memory");

        let data_dir = data_dir.as_ref();

        fs::create_dir_all(data_dir).await?;

        let state_path = data_dir.join("state.json");
        let state: WidgetState = load_json(&state_path).await?;

        tracing::info!("Memory initialized successfully");

        Ok(Self {
            state: Arc::new(RwLock::new(state)),
            state_path,
        })
    }

    pub async fn get_state(&self) -> WidgetState {
        self.state.read().await.clone()
    }

    pub async fn update_state<F>(&self, update: F) -> anyhow::Result<WidgetState>
    where
        F: FnOnce(&mut WidgetState) -> anyhow::Result<()>,
    {
        let mut state = self.state.write().await;

        let mut updated_state = state.clone();

        update(&mut updated_state)?;

        save_json(&self.state_path, &updated_state).await?;

        *state = updated_state;

        Ok(state.clone())
    }
}
async fn load_json<T>(path: &Path) -> anyhow::Result<T>
where
    T: DeserializeOwned + Serialize + Default,
{
    match fs::read_to_string(path).await {
        Ok(content) => {
            if content.trim().is_empty() {
                let value = T::default();

                save_json(path, &value).await?;

                return Ok(value);
            }

            let value = serde_json::from_str(&content).map_err(|error| {
                anyhow::anyhow!("Failed to parse {}: {}", path.display(), error)
            })?;

            Ok(value)
        }

        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            let value = T::default();

            save_json(path, &value).await?;

            Ok(value)
        }

        Err(error) => Err(error.into()),
    }
}

async fn save_json<T>(path: &Path, value: &T) -> anyhow::Result<()>
where
    T: Serialize,
{
    use tokio::io::AsyncWriteExt;

    let content = serde_json::to_vec_pretty(value)?;

    let temp_path = path.with_extension("tmp");

    let mut options = fs::OpenOptions::new();

    options.write(true).create_new(true);

    // Restrict file access on Linux and macOS.
    #[cfg(unix)]
    options.mode(0o600);

    let mut file = options.open(&temp_path).await?;

    let result: anyhow::Result<()> = async {
        file.write_all(&content).await?;
        file.sync_all().await?;

        drop(file);

        fs::rename(&temp_path, path).await?;

        Ok(())
    }
    .await;

    if result.is_err() {
        let _ = fs::remove_file(&temp_path).await;
    }

    result
}
