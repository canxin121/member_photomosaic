use anyhow::Result;
use serde::Deserialize;

// 下载头像功能的配置
#[derive(Debug, Deserialize)]
pub struct DownloadConfig {
    pub api_url: String,
    pub token: String,
    pub group_id: String,
    #[serde(default = "default_output_dir")]
    pub output_dir: String,
    #[serde(default = "default_retry")]
    pub retry: usize,
    #[serde(default = "default_concurrency")]
    pub concurrency: usize,
}

fn default_output_dir() -> String {
    "avatars".to_string()
}

fn default_retry() -> usize {
    3
}

fn default_concurrency() -> usize {
    8
}

pub async fn load_download_config(path: &str) -> Result<DownloadConfig> {
    let content = tokio::fs::read_to_string(path).await?;
    let cfg: DownloadConfig = toml::from_str(&content)?;
    Ok(cfg)
}

// 拼图功能的配置（与下载分离）
#[derive(Debug, Deserialize, Clone)]
pub struct MosaicConfig {
    pub library_dir: String,
    pub input_image: String,
    pub output_image: String,
    #[serde(default)]
    pub width: Option<u32>,
    #[serde(default)]
    pub height: Option<u32>,
    #[serde(default)]
    pub collage: Option<bool>,
    #[serde(default)]
    pub distance: Option<u32>,
    #[serde(default)]
    pub scale: Option<f32>,
    // 进阶调参
    #[serde(default)]
    pub metric: Option<String>,   // subpixel | wavelet
    #[serde(default)]
    pub search: Option<String>,   // local | global
    #[serde(default)]
    pub cheat: Option<f32>,       // percent 0-100
    #[serde(default)]
    pub y_weight: Option<f32>,
    #[serde(default)]
    pub i_weight: Option<f32>,
    #[serde(default)]
    pub q_weight: Option<f32>,
}

pub async fn load_mosaic_config(path: &str) -> Result<MosaicConfig> {
    let content = tokio::fs::read_to_string(path).await?;
    let cfg: MosaicConfig = toml::from_str(&content)?;
    Ok(cfg)
}
