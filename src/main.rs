use anyhow::Result;
use clap::{Parser, Subcommand};
use member_photomosaic::config::{
    DownloadConfig, MosaicConfig, load_download_config, load_mosaic_config,
};
use member_photomosaic::mosaic::{MosaicOptions, prepare_library, run_metapixel};
use member_photomosaic::{avatar::download_avatar_with_retry, member::get_member_list};

#[derive(Debug, Parser)]
#[command(name = "member_photomosaic", version, about = "QQ avatars downloader and photomosaic tool", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// 下载群头像（使用 download.toml 配置）
    Download {
        /// 下载配置文件路径 (TOML)
        #[arg(
            short,
            long,
            value_name = "FILE",
            default_value = "assets/download.toml"
        )]
        config: String,
    },
    /// 使用 metapixel 进行拼图（使用 mosaic.toml 配置）
    Mosaic {
        /// 拼图配置文件路径 (TOML)
        #[arg(short, long, value_name = "FILE", default_value = "assets/mosaic.toml")]
        config: String,
    },
    /// 使用 metapixel-prepare 从图片目录生成图库（无需 TOML）
    Prepare {
        /// 源图片目录（包含许多小图）
        #[arg(short = 's', long)]
        source_dir: String,
        /// 生成的图库目录
        #[arg(short = 'l', long, default_value = "avatars-library")]
        library_dir: String,
        /// 小图宽度
        #[arg(long)]
        width: Option<u32>,
        /// 小图高度
        #[arg(long)]
        height: Option<u32>,
        /// 递归处理子目录
        #[arg(long, default_value_t = true)]
        recursive: bool,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Some(Commands::Download { config }) => {
            let client = reqwest::Client::new();
            let cfg: DownloadConfig = load_download_config(&config).await?;
            let response =
                get_member_list(&client, &cfg.api_url, &cfg.token, &cfg.group_id).await?;
            tokio::fs::create_dir_all(&cfg.output_dir).await?;
            let retry = cfg.retry;
            let dir = cfg.output_dir.clone();
            let concurrency = cfg.concurrency.max(1);

            use futures::{stream, StreamExt};
            let results = stream::iter(response.data.iter().map(|member| member.user_id))
                .map(|user_id| {
                    download_avatar_with_retry(&client, &dir, user_id, retry)
                })
                .buffer_unordered(concurrency)
                .collect::<Vec<_>>()
                .await;
            let failed: Vec<i64> = results.into_iter().flatten().collect();
            if !failed.is_empty() {
                println!("下载失败的 user_id: {:?}", failed);
            } else {
                println!("全部头像下载成功");
            }
        }
        Some(Commands::Mosaic { config }) => {
            let mcfg: MosaicConfig = load_mosaic_config(&config).await?;
            let opts = MosaicOptions {
                width: mcfg.width,
                height: mcfg.height,
                collage: mcfg.collage.unwrap_or(false),
                distance: mcfg.distance,
                scale: mcfg.scale,
                metric: mcfg.metric,
                search: mcfg.search,
                cheat: mcfg.cheat,
                y_weight: mcfg.y_weight,
                i_weight: mcfg.i_weight,
                q_weight: mcfg.q_weight,
            };
            run_metapixel(
                &mcfg.library_dir,
                &mcfg.input_image,
                &mcfg.output_image,
                opts,
            )
            .await?;
            println!("拼图完成: {}", &mcfg.output_image);
        }
        Some(Commands::Prepare {
            source_dir,
            library_dir,
            width,
            height,
            recursive,
        }) => {
            prepare_library(&source_dir, &library_dir, width, height, recursive).await?;
            println!("图库已生成: {}", library_dir);
        }
        None => {
            eprintln!("请指定子命令：download | mosaic | prepare。使用 --help 查看用法。");
        }
    }
    Ok(())
}
