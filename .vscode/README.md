# VSCode Run-on-Save 配置说明

## 功能
当你保存 `leetcode-rs/src/**/*.rs` 文件时，自动触发脚本更新 `leetcode-rs/src/lib.rs`，从而让 rust-analyzer 重新分析项目。

## 安装步骤

### 1. 安装 VSCode 插件
在 VSCode 中安装 **Run on Save** 插件：
- 插件 ID: `emeraldwalk.RunOnSave`
- 或在扩展市场搜索 "Run on Save"

### 2. 配置已完成
- ✅ `.vscode/settings.json` - VSCode 配置文件
- ✅ `.vscode/onsave.ps1` - PowerShell 自动化脚本

### 3. 设置 PowerShell 执行策略（首次使用）
如果遇到执行策略限制，在 PowerShell 中运行：
```powershell
Set-ExecutionPolicy -ExecutionPolicy RemoteSigned -Scope CurrentUser
```

## 工作原理

1. 当你保存 `.rs` 文件时（例如 `9_回文数.rs`）
2. Run on Save 插件检测到文件变化
3. 自动执行 `onsave.ps1` 脚本，传入文件名
4. 脚本修改 `leetcode-rs/src/lib.rs` 中的：
   - `CURRENT` 变量值
   - `automod::dir!` 的 `pub` 关键字（切换状态）
5. rust-analyzer 检测到 `lib.rs` 变化，重新分析项目

## 测试
保存任意 `.rs` 文件，在 VSCode 输出面板查看执行日志。

## 故障排除

### 脚本没有执行
- 检查是否安装了 Run on Save 插件
- 检查 VSCode 输出面板的错误信息
- 确认 PowerShell 执行策略已设置

### 权限错误
运行以下命令允许脚本执行：
```powershell
Set-ExecutionPolicy -ExecutionPolicy Bypass -Scope Process
```

### 路径问题
确保 `leetcode-rs/src/lib.rs` 文件存在。

