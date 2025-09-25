use anyhow::{bail, Context, Result};
use std::path::Path;
use tokio::process::Command;

#[derive(Debug, Clone, Default)]
pub struct MosaicOptions {
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub collage: bool,
    pub distance: Option<u32>,
    pub scale: Option<f32>,
    pub metric: Option<String>,
    pub search: Option<String>,
    pub cheat: Option<f32>,
    pub y_weight: Option<f32>,
    pub i_weight: Option<f32>,
    pub q_weight: Option<f32>,
}

pub async fn run_metapixel(
    library_dir: &str,
    input_image: &str,
    output_image: &str,
    opts: MosaicOptions,
) -> Result<()> {
    if let Some(parent) = Path::new(output_image).parent() {
        if !parent.as_os_str().is_empty() {
            tokio::fs::create_dir_all(parent)
                .await
                .with_context(|| format!("创建输出目录失败: {}", parent.display()))?;
        }
    }

    let mut cmd = Command::new("metapixel");
    cmd.arg("--metapixel")
        .arg(input_image)
        .arg(output_image)
        .arg("-l")
        .arg(library_dir);

    if let Some(w) = opts.width {
        cmd.arg("--width").arg(w.to_string());
    }
    if let Some(h) = opts.height {
        cmd.arg("--height").arg(h.to_string());
    }
    if let Some(d) = opts.distance {
        cmd.arg("--distance").arg(d.to_string());
    }
    if let Some(s) = opts.scale {
        cmd.arg("--scale").arg(format!("{}", s));
    }
    if opts.collage {
        cmd.arg("--collage");
    }
    if let Some(metric) = opts.metric.as_deref() { cmd.arg("--metric").arg(metric); }
    if let Some(search) = opts.search.as_deref() { cmd.arg("--search").arg(search); }
    if let Some(cheat) = opts.cheat { cmd.arg("--cheat").arg(format!("{}", cheat)); }
    if let Some(y) = opts.y_weight { cmd.arg("--y-weight").arg(format!("{}", y)); }
    if let Some(i) = opts.i_weight { cmd.arg("--i-weight").arg(format!("{}", i)); }
    if let Some(q) = opts.q_weight { cmd.arg("--q-weight").arg(format!("{}", q)); }

    let status = cmd.status().await.with_context(|| {
        "无法启动 metapixel，请确认其已安装并在 PATH 中 (例如: sudo dnf install metapixel 或 sudo apt install metapixel)"
    })?;
    if !status.success() {
        bail!("metapixel 执行失败，退出码: {:?}", status.code());
    }
    Ok(())
}

pub async fn prepare_library(
    source_dir: &str,
    library_dir: &str,
    width: Option<u32>,
    height: Option<u32>,
    recursive: bool,
) -> Result<()> {
    tokio::fs::create_dir_all(library_dir).await.ok();

    let mut cmd = Command::new("metapixel-prepare");
    if recursive { cmd.arg("-r"); }
    if let Some(w) = width { cmd.arg("--width").arg(w.to_string()); }
    if let Some(h) = height { cmd.arg("--height").arg(h.to_string()); }
    cmd.arg(source_dir).arg(library_dir);

    let status = cmd.status().await.with_context(|| {
        "无法启动 metapixel-prepare，请确认其已安装并在 PATH 中 (例如: sudo dnf install metapixel 或 sudo apt install metapixel)"
    })?;
    if !status.success() {
        bail!("metapixel-prepare 执行失败，退出码: {:?}", status.code());
    }
    Ok(())
}
