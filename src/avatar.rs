use anyhow::{Context, Result};
use futures_util::StreamExt;
use image::{GenericImageView, ImageFormat};

pub fn get_avatar_url(user_id: i64) -> String {
    format!("https://q1.qlogo.cn/g?b=qq&nk={}&s=640", user_id)
}

pub async fn download_avatar(client: &reqwest::Client, dir: &str, user_id: i64) -> Result<()> {
    // 最终统一输出 png 50x50
    let final_path = format!("{}/{}.png", dir, user_id);
    if tokio::fs::try_exists(&final_path).await? {
        return Ok(());
    }

    // 临时原始文件（无后缀）
    let tmp_path = format!("{}/{}", dir, user_id);
    if tokio::fs::try_exists(&tmp_path).await? {
        tokio::fs::remove_file(&tmp_path).await.ok();
    }

    let url = get_avatar_url(user_id);
    let response = client
        .get(&url)
        .send()
        .await
        .with_context(|| format!("请求头像失败 user_id={} url={}", user_id, url))?;

    // 下载到内存（头像文件通常较小，可直接聚合，比先落盘再读简单；仍然保留流式避免一次性巨大内存占用）
    let mut bytes: Vec<u8> = Vec::with_capacity(16 * 1024);
    let mut stream = response.bytes_stream();
    while let Some(chunk) = stream.next().await {
        bytes.extend_from_slice(&chunk?);
    }

    // 识别格式（如果失败，交给 image 猜测）
    let format = infer::get(&bytes).and_then(|k| match k.mime_type() {
        "image/jpeg" => Some(ImageFormat::Jpeg),
        "image/png" => Some(ImageFormat::Png),
        "image/webp" => Some(ImageFormat::WebP),
        "image/gif" => Some(ImageFormat::Gif),
        _ => None,
    });

    // 解码
    let dyn_img = if let Some(fmt) = format {
        image::load_from_memory_with_format(&bytes, fmt)
            .with_context(|| format!("解码图像失败 user_id={} format={:?}", user_id, fmt))?
    } else {
        image::load_from_memory(&bytes)
            .with_context(|| format!("解码图像失败(自动猜测) user_id={}", user_id))?
    };

    // 缩放到 50x50（保持比例后再填充 or 直接拉伸？这里直接保持比例并填充透明背景）
    let resized = {
        use image::{Rgba, imageops::FilterType};
        let target_w = 50u32;
        let target_h = 50u32;
        let (w, h) = dyn_img.dimensions();
        let scale = f32::min(target_w as f32 / w as f32, target_h as f32 / h as f32);
        let new_w = (w as f32 * scale).max(1.0).round() as u32;
        let new_h = (h as f32 * scale).max(1.0).round() as u32;
        let resized_core = dyn_img.resize_exact(new_w, new_h, FilterType::Lanczos3);
        // 居中贴到 50x50 RGBA 画布（透明背景）
        let mut canvas = image::RgbaImage::new(target_w, target_h);
        for px in canvas.pixels_mut() {
            *px = Rgba([0u8, 0u8, 0u8, 0u8]);
        }
        let off_x = (target_w.saturating_sub(new_w)) / 2;
        let off_y = (target_h.saturating_sub(new_h)) / 2;
        image::imageops::overlay(
            &mut canvas,
            &resized_core.to_rgba8(),
            off_x.into(),
            off_y.into(),
        );
        image::DynamicImage::ImageRgba8(canvas)
    };

    // 写 PNG（添加 sRGB 信息）
    {
        use png::{BitDepth, ColorType, Encoder};
        let mut buf = Vec::new();
        {
            let mut encoder = Encoder::new(&mut buf, 50, 50);
            encoder.set_color(ColorType::Rgba);
            encoder.set_depth(BitDepth::Eight);
            encoder.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
            let mut writer = encoder.write_header()?;
            let rgba = resized.to_rgba8();
            writer.write_image_data(&rgba)?;
        }
        // 原子写：先写 tmp，再 rename
        let mut tmp_file = tokio::fs::File::create(&tmp_path).await?;
        use tokio::io::AsyncWriteExt as _; // 覆盖前面的导入影响
        tmp_file.write_all(&buf).await?;
        tmp_file.flush().await?;
        drop(tmp_file);
        tokio::fs::rename(&tmp_path, &final_path).await?;
    }

    Ok(())
}
pub async fn download_avatar_with_retry(
    client: &reqwest::Client,
    dir: &str,
    user_id: i64,
    retry: usize,
) -> Option<i64> {
    let mut last_err = None;
    for _ in 0..retry {
        match download_avatar(client, dir, user_id).await {
            Ok(_) => return None,
            Err(e) => last_err = Some(e),
        }
    }
    eprintln!("[WARN] 下载 user_id={} 失败: {:?}", user_id, last_err);
    Some(user_id)
}
