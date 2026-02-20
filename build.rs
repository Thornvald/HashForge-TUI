#[cfg(windows)]
fn main() {
    use std::env;
    use std::path::PathBuf;

    println!("cargo:rerun-if-changed=logo.png");

    let target = env::var("TARGET").unwrap_or_default();
    if !target.contains("windows") {
        return;
    }

    let logo_png = PathBuf::from("logo.png");
    if !logo_png.exists() {
        panic!("logo.png not found in project root");
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR is not set"));
    let icon_path = out_dir.join("hashforge-icon.ico");

    let logo = image::open(&logo_png)
        .unwrap_or_else(|e| panic!("failed to read logo.png: {e}"))
        .resize_exact(256, 256, image::imageops::FilterType::Lanczos3);

    logo.save_with_format(&icon_path, image::ImageFormat::Ico)
        .unwrap_or_else(|e| panic!("failed to write ico icon: {e}"));

    let mut res = winres::WindowsResource::new();
    res.set_icon(icon_path.to_string_lossy().as_ref());
    res.set("ProductName", "HashForge TUI");
    res.set(
        "FileDescription",
        "Hash and compare files/directories from terminal",
    );
    res.set("InternalName", "HashForge-TUI");
    res.set("OriginalFilename", "HashForge-TUI.exe");

    res.compile()
        .unwrap_or_else(|e| panic!("failed to compile Windows resources: {e}"));
}

#[cfg(not(windows))]
fn main() {
    println!("cargo:rerun-if-changed=logo.png");
}
