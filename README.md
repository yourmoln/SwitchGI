<h1 align="center">SwitchGI - 原神服务器切换器</h1>

<p align="center">一个基于 Tauri 开发的原神官服与B站服切换工具，支持快速切换游戏服务器环境。</p>
<p align="center">
  <a href="https://github.com/yourmoln/SwitchGI">
    <img src="https://raw.githubusercontent.com/yourmoln/SwitchGI/main/src-tauri/icons/128x128.png" alt="Logo">
  </a>
  <h3 align="center">SwitchGI</h3>
</p>

## 功能特性

- 🎮 支持原神官服与B站服之间的快速切换
- 🚀 基于 Tauri 框架，轻量高效
- 💻 现代化的用户界面
- 🔧 简单易用的操作流程

## 使用前准备

### 重要提示
**官服使用切换器前，需要先进行以下操作：**

1. 将项目中的 `src-tauri\data\PCGameSDK.dll` 文件复制到原神游戏目录下的`Genshin Impact bilibili\games\Genshin Impact Game\YuanShen_Data\Plugins\PCGameSDK.dll`

B服请忽略
## 安装使用

### 开发环境搭建

1. 克隆项目到本地
```bash
git clone <repository-url>
cd SwitchGI
```

2. 开发模式运行
```bash
cargo tauri dev
```

3. 构建发布版本
```bash
cargo tauri build
```

### 直接使用

1. 下载releases中的 `SwitchGI.exe`
3. 按照界面提示进行操作

## 使用说明

1. **准备工作**：确保已按照上述说明放置 `PCGameSDK.dll` 文件（仅官服）
2. **启动程序**：运行 SwitchGI 应用程序
3. **选择服务器**：在界面中选择要切换的目标服务器
4. **执行切换**：点击切换按钮
5. **启动游戏**：切换完成后即可正常启动对应服务器的游戏


⚠️ **重要警告**

- 使用本工具产生的任何问题，开发者不承担责任

## 技术栈

- **前端**: HTML5 + CSS3 + Vanilla JavaScript
- **后端**: Tauri (Rust)
- **构建工具**: Tauri CLI
- **包管理**: cargo

## 开发

### 推荐开发环境

- [VS Code](https://code.visualstudio.com/) + [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode) + [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)

### 项目结构

```
SwitchGI/
├── src/                 # 前端源码
│   ├── index.html      # 主页面
│   ├── main.js         # 主要逻辑
│   └── styles.css      # 样式文件
├── src-tauri/          # Tauri 后端
│   ├── src/            # Rust 源码
│   ├── data/           # 数据文件
│   └── Cargo.toml      # Rust 配置
└── README.md           # 项目说明
```

## 贡献

欢迎提交 Issue 和 Pull Request 来帮助改进这个项目。

## 许可证

本项目遵循 GNU 许可证。

## 免责声明

本工具仅供学习和研究使用，使用者需要承担使用本工具可能带来的一切风险。开发者不对使用本工具造成的任何损失负责。请在法律允许的范围内使用本工具。
