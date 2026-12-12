#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

/// 便携（绿色）模式：exe 同目录存在 `portable.marker` 时，把本进程的
/// `APPDATA` / `LOCALAPPDATA` 重定向到 exe 旁边的 `Data\`，让配置、日志、
/// WebView 缓存全部落在程序目录里（删除目录即卸载）。
///
/// 必须在 `run()` 之前执行——所有路径解析（配置、日志、WebView2 用户目录）
/// 都读这两个环境变量；重定向只影响本进程树，系统其余部分不受影响。
/// 安装版 / 测试版目录没有标记文件，行为与从前完全一致。
fn enable_portable_mode() {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let Some(dir) = exe.parent() else {
        return;
    };
    if !dir.join("portable.marker").exists() {
        return;
    }
    let roaming_root = dir.join("Data").join("Roaming");
    let local_root = dir.join("Data").join("Local");
    if std::fs::create_dir_all(roaming_root.join("com.axonkey.app")).is_err()
        || std::fs::create_dir_all(local_root.join("com.axonkey.app")).is_err()
    {
        return;
    }
    std::env::set_var("APPDATA", &roaming_root);
    std::env::set_var("LOCALAPPDATA", &local_root);
}

fn main() {
    enable_portable_mode();
    axonkey_lib::run()
}
