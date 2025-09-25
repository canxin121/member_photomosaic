# member_photomosaic

一个用于：
1. 通过 HTTP 接口获取 QQ 群成员列表并批量下载头像（自动按 50x50 PNG 透明背景标准化）。
2. 使用 `metapixel-prepare` 生成图库。
3. 使用 `metapixel` 生成照片马赛克（Photomosaic）。

> 提示：本仓库本身不提供获取 QQ 群成员列表的后端接口；你需要一个兼容的 API 并把其地址、token 等写进配置。

## 功能概览

| 功能       | 命令       | 说明                                                |
| ---------- | ---------- | --------------------------------------------------- |
| 下载头像   | `download` | 读取 `download.toml`，并发下载，失败重试            |
| 准备图库   | `prepare`  | 调用 `metapixel-prepare` 把一批小图转换为可检索图库 |
| 生成马赛克 | `mosaic`   | 调用 `metapixel` 用主图 + 图库生成人像/图片马赛克   |

## 效果展示
![效果展示](assets/thu.png)

## 运行环境 / 依赖

### 必需
- Linux / macOS（Windows 也可尝试，但命令示例以 fish / bash 思路为主）
- Rust 工具链（1.75+ 建议使用最新 stable）
- 已安装 `metapixel`（用于 `prepare` 与 `mosaic` 子命令）

### 安装 metapixel
不同发行版：

```fish
# Debian / Ubuntu
sudo apt update
sudo apt install -y metapixel

# Fedora / CentOS Stream / RHEL (有 EPEL 时)
sudo dnf install -y metapixel

# Arch
sudo pacman -S metapixel
```

如果发行版仓库没有，可搜索 AUR / 源码安装。

### Rust 安装（若未安装）

```fish
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
fish -c 'set -U fish_user_paths $HOME/.cargo/bin $fish_user_paths'
rustc -V
```

### 项目使用的主要依赖（Rust Crates）
- `reqwest`：HTTP 客户端
- `tokio`：异步运行时
- `serde` / `serde_json` / `toml`：配置与接口序列化
- `image`：图像处理与缩放
- `infer`：根据字节流推测文件类型
- `png`：显式写出 PNG 并附加 sRGB chunk
- `anyhow`：错误处理
- `clap`：命令行解析

## 构建

```fish
cargo build --release
```

产物：`cargo run --release --`

## 配置文件

### 1. 下载配置 `assets/download.toml`
字段说明：
- `api_url`：获取群成员列表的接口地址
- `token`：Bearer Token（如果你的服务需要）
- `group_id`：群号
- `output_dir`：头像保存目录（默认 `avatars`）
- `retry`：单个头像下载失败重试次数（默认 3）
- `concurrency`：并发数（默认 8）

示例：

```toml
api_url = "http://127.0.0.1:2333/get_group_member_list"
token = "replace-with-your-token"
group_id = "123456789"
output_dir = "avatars"
retry = 3
concurrency = 16
```

### 2. 拼图配置 `assets/mosaic.toml`
字段说明：
- `library_dir`：通过 `prepare` 生成的图库目录
- `input_image`：需要被打散成马赛克的原始图片（JPEG/PNG 等）
- `output_image`：输出结果文件路径
- `width` / `height`：小图尺寸（与准备图库时保持一致）
- `collage`：是否生成拼贴模式（`true/false`）
- `distance`：metapixel 允许的重复距离（去重控制）
- `scale`：缩放比例
- `metric`：匹配度算法（如 `subpixel` / `wavelet`）
- `search`：`local` / `global`
- `cheat`：作弊百分比（metapixel 参数，允许更高复用）
- `y_weight` / `i_weight` / `q_weight`：颜色权重

示例：

```toml
library_dir = "avatars-library"
input_image = "assets/example.png"
output_image = "output/mosaic.png"
width = 50
height = 50
collage = false
distance = 12
scale = 1.0
metric = "subpixel"
search = "local"
cheat = 0.0
y_weight = 1.0
i_weight = 1.0
q_weight = 1.0
```

## 使用示例

### 查看帮助
```fish
cargo run --release -- --help
```

### 1. 下载群成员头像
```fish
cargo run --release -- download \
  --config assets/download.toml
```
执行后：
- 若目录不存在会自动创建
- 每个用户输出为：`avatars/<user_id>.png`（50x50，透明背景居中）
- 失败重试，最终失败列表会打印

### 2. 准备图库（供 metapixel 使用）
假设你已下载好多张 50x50 头像在 `avatars/`：
```fish
cargo run --release -- prepare \
  --source-dir avatars \
  --library-dir avatars-library \
  --width 50 --height 50
```
参数：
- `--recursive`（默认 true）可遍历子目录；关闭可显式传 `--no-recursive`（当前实现里为布尔默认 true，未加否定参数——如果需要可在后续改造）。

### 3. 生成马赛克
```fish
cargo run --release -- mosaic \
  --config assets/mosaic.toml
```
输出文件位于配置中的 `output_image`。

## 工作流程建议
1. 准备后端接口（或抓包获得群成员列表 JSON 格式并写脚本代替）
2. 填写 `download.toml` -> 运行 `download`
3. 用下载的头像生成图库：`prepare`
4. 准备主图 & 填写 `mosaic.toml` -> 运行 `mosaic`
5. 视效果调参（`distance`, `metric`, `search`, `cheat` 等）

## 许可证
MIT License

